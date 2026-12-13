use crate::{
    arcade, bulkhead,
    game::{Drone, EventKind, Game, Phase, Power},
    mesh::{rgb, Geo, Mesh},
    models, world,
};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3};
use raylib_sys as rl;
use std::f32::consts::{PI, TAU};
use std::ffi::CString;
#[path = "scene/bloom.rs"]
mod bloom;
#[path = "scene/bridge.rs"]
mod bridge;
#[path = "scene/climb.rs"]
mod climb;
#[path = "scene/convoy.rs"]
mod convoy;
#[path = "scene/episodes.rs"]
mod episodes;
#[path = "scene/locks.rs"]
mod locks;
#[path = "scene/rescue.rs"]
mod rescue;

pub const PAPER: u32 = 0xfff2cf;
pub const NAVY: u32 = 0x0c1324;
pub const ICE: u32 = 0x43ffe2;
pub const FIRE: u32 = 0xff4627;
pub const GOLD: u32 = 0xffcf51;
pub const MAGENTA: u32 = 0xff50ab;

impl Power {
    pub fn color(self) -> u32 {
        match self {
            Self::Spread => ICE,
            Self::Rapid => GOLD,
            Self::Laser => MAGENTA,
        }
    }
    fn model(self) -> usize {
        match self {
            Self::Spread => 0,
            Self::Rapid => 1,
            Self::Laser => 2,
        }
    }
}

pub fn tint(rgb: u32, alpha: u8) -> rl::Color {
    rl::Color {
        r: (rgb >> 16) as u8,
        g: (rgb >> 8) as u8,
        b: rgb as u8,
        a: alpha,
    }
}
pub fn pt(pos: Vec2) -> rl::Vector2 {
    rl::Vector2 { x: pos.x, y: pos.y }
}
pub fn rect(left: f32, top: f32, width: f32, height: f32) -> rl::Rectangle {
    rl::Rectangle {
        x: left,
        y: top,
        width,
        height,
    }
}

#[derive(Default, Clone, Copy)]
pub struct Cost {
    pub draws: usize,
    pub tris: usize,
}

struct Lighting {
    shader: rl::Shader,
    location: i32,
    fog: [f32; 3],
    cost: Cost,
}

impl Lighting {
    unsafe fn load() -> Self {
        let es = rl::rlGetVersion() >= 5;
        let header = if es {
            "#version 300 es\nprecision highp float;\n"
        } else {
            "#version 330\n"
        };
        let vert = CString::new(format!("{}{}", header, include_str!("hull.vert"))).unwrap();
        let frag = CString::new(format!(
            "{header}in vec3 paint; out vec4 color; void main(){{color=vec4(paint,1.0);}}"
        ))
        .unwrap();
        let shader = rl::LoadShaderFromMemory(vert.as_ptr(), frag.as_ptr());
        assert!(
            shader.id != 0 && shader.id != rl::rlGetShaderIdDefault(),
            "Hull shader unavailable"
        );
        let location = rl::GetShaderLocation(shader, c"payload[0]".as_ptr());
        assert!(location >= 0);
        Self {
            shader,
            location,
            fog: [0.; 3],
            cost: Cost::default(),
        }
    }
    unsafe fn draw(&mut self, model: &Mesh, matrix: Mat4, angle: f32, flash: f32, mode: Layer) {
        let mut values = [0f32; 28];
        values[..16].copy_from_slice(&matrix.to_cols_array());
        let sun = Quat::from_rotation_y(-angle) * vec3(-0.49, 0.77, 0.41);
        values[16..19].copy_from_slice(&sun.to_array());
        values[19] = if matches!(mode, Layer::Scene) {
            0.92
        } else {
            0.
        };
        values[20..23].copy_from_slice(&self.fog);
        values[23] = if matches!(mode, Layer::Backdrop) {
            1.
        } else {
            0.
        };
        values[24] = flash.clamp(0., 1.);
        values[25] = if matches!(mode, Layer::Near) { 1. } else { 0. };
        rl::rlSetUniform(self.location, values.as_ptr().cast(), 3, 7);
        model.draw();
        self.cost.draws += 1;
        self.cost.tris += model.triangles;
    }
}
enum Layer {
    Scene,
    Backdrop,
    Near,
}
impl Drop for Lighting {
    fn drop(&mut self) {
        unsafe { rl::UnloadShader(self.shader) }
    }
}

struct Locale {
    chapter: episodes::Set,
    extraction: Option<rescue::Flight>,
    index: usize,
    sky: Mesh,
    side: Mesh,
    floor: Mesh,
    boss: Mesh,
    part: Mesh,
    flood: Option<Mesh>,
}
impl Locale {
    unsafe fn load(index: usize) -> Self {
        let flood = if matches!(index, 1 | 5) {
            let mut sheet = Geo::new();
            let (base, ripple) = if index == 1 {
                (0x087e9b, 0x40e0e6)
            } else {
                (0xdd3012, 0xffb135)
            };
            sheet.quad(
                [-76., 0., -76.],
                [-76., 0., 76.],
                [76., 0., 76.],
                [76., 0., -76.],
                base,
            );
            for step in 0..76 {
                let across = (step * 47 % 59) as f32 - 30.;
                let depth = (step * 37 % 53) as f32 - 28.;
                sheet.tri(
                    [across, 0.03, depth],
                    [across + 1.3, 0.04, depth + 0.15],
                    [across + 4.6, 0.03, depth],
                    ripple,
                );
            }
            Some(Mesh::new(sheet))
        } else {
            None
        };
        Self {
            chapter: episodes::Set::new(index),
            extraction: (index == 7).then(|| rescue::Flight::load()),
            index,
            sky: Mesh::new(world::horizon(index)),
            side: Mesh::new(world::vista(index)),
            floor: Mesh::new(world::platform(index)),
            boss: Mesh::new(models::boss(index)),
            part: Mesh::new(models::segment(index)),
            flood,
        }
    }
}

struct Ember {
    pos: Vec3,
    velocity: Vec3,
    age: f32,
    duration: f32,
    color: u32,
}
#[derive(Default)]
pub struct Motion {
    sparks: Vec<Ember>,
    rings: Vec<Shock>,
    breach: Option<(Vec3, f32)>,
    pub restored: f32,
    pub supply: f32,
    pub leap: f32,
    pub shake: f32,
    pub recoil: f32,
    pub hit: f32,
    pub hurt: f32,
    pub picked: f32,
    pub landed: f32,
    pub stopped: f32,
    pub checkpoint: f32,
    pub seconds: f32,
}
struct Shock {
    pos: Vec3,
    age: f32,
    color: u32,
}
impl Motion {
    pub fn revive(&mut self) {
        self.restored = 1.6;
        self.shake = 0.;
        self.hurt = 0.;
        self.picked = 0.;
        self.leap = 0.;
        self.stopped = 0.;
    }
    pub fn tick(&mut self, dt: f32) {
        self.seconds += dt;
        if let Some((position, age)) = self.breach {
            self.breach = (age < 0.9).then_some((position, age + dt));
        }
        self.recoil *= (-dt * 21.).exp();
        self.shake *= (-dt * 17.).exp();
        self.landed *= (-dt * 12.).exp();
        for timer in [
            &mut self.hit,
            &mut self.hurt,
            &mut self.picked,
            &mut self.stopped,
            &mut self.checkpoint,
            &mut self.restored,
            &mut self.supply,
            &mut self.leap,
        ] {
            *timer = (*timer - dt).max(0.);
        }
        for spark in &mut self.sparks {
            spark.age += dt;
            spark.pos += spark.velocity * dt;
            spark.velocity.y -= 12. * dt;
        }
        self.sparks.retain(|spark| spark.age < spark.duration);
        self.rings.retain_mut(|ring| {
            ring.age += dt;
            ring.age < 0.32
        });
    }
    pub fn effect(&mut self, event: EventKind, pos: Vec3) {
        use EventKind::*;
        let (count, color, speed) = match event {
            Shot => {
                self.recoil = 1.;
                self.shake = self.shake.max(0.12);
                return;
            }
            Hit | BossHit => {
                self.hit = 0.12;
                self.shake = self.shake.max(0.22);
                (5, GOLD, 4.)
            }
            Kill => {
                self.rings.push(Shock {
                    pos,
                    age: 0.,
                    color: GOLD,
                });
                self.shake = self.shake.max(0.72);
                self.stopped = self.stopped.max(0.038);
                self.hit = 0.22;
                (24, FIRE, 7.5)
            }
            Crash => {
                self.shake = self.shake.max(0.5);
                self.rings.push(Shock {
                    pos,
                    age: 0.,
                    color: FIRE,
                });
                (19, GOLD, 7.2)
            }
            Splash => {
                self.shake = self.shake.max(0.19);
                (18, ICE, 5.6)
            }
            Pulse => {
                self.rings.push(Shock {
                    pos,
                    age: 0.,
                    color: ICE,
                });
                (9, ICE, 3.4)
            }
            Hurt => {
                self.shake = 1.;
                self.hurt = 0.4;
                self.stopped = 0.055;
                return;
            }
            Pickup => {
                self.supply = 0.;
                self.picked = 1.4;
                (17, ICE, 4.)
            }
            Breach => {
                self.shake = 1.;
                self.stopped = 0.085;
                self.breach = Some((pos, 0.));
                for sign in [-1., 1.] {
                    self.rings.push(Shock {
                        pos: pos + Vec3::X * sign * 2.35,
                        age: 0.,
                        color: FIRE,
                    });
                }
                (36, GOLD, 10.)
            }
            Drop => {
                self.supply = 1.4;
                self.rings.push(Shock {
                    pos,
                    age: 0.,
                    color: ICE,
                });
                (20, ICE, 5.5)
            }
            Jump => {
                self.leap = 0.78;
                return;
            }
            Rise => {
                self.shake = 1.;
                (22, FIRE, 10.)
            }
            Clear => {
                self.shake = 1.;
                (50, GOLD, 12.)
            }
            Land => {
                self.leap = 0.;
                self.landed = 1.;
                return;
            }
            Checkpoint => {
                self.checkpoint = 1.75;
                return;
            }
            _ => return,
        };
        for index in 0..count {
            if self.sparks.len() >= 96 {
                break;
            }
            let angle = self.seconds * 17. + index as f32 * 2.4;
            let velocity = vec3(
                angle.cos(),
                ((index * 13) % 17) as f32 * 0.11 - 0.52,
                angle.sin(),
            ) * speed;
            self.sparks.push(Ember {
                pos,
                velocity,
                age: 0.,
                duration: 0.13 + (index % 7) as f32 * 0.052,
                color: if index % 3 == 0 { PAPER } else { color },
            });
        }
    }
}

const STRIDES: usize = 16;
struct Infantry {
    poses: [Mesh; STRIDES + 2],
}

impl Infantry {
    unsafe fn new() -> Self {
        let suit = arcade::runner();
        let limbs = [-1., 1.].map(|sign| (sign, arcade::arm(sign), arcade::leg(sign)));
        let poses = std::array::from_fn(|index| {
            let mut pose = Geo::new();
            for step in 0..10 {
                let edge = |step: usize| {
                    let (sine, cosine) = (step as f32 * TAU / 10.).sin_cos();
                    [0.61 * sine, 0.026, 0.4 * cosine]
                };
                pose.tri([0., 0.026, 0.], edge(step), edge(step + 1), 0x182336);
            }
            let braced = index >= STRIDES;
            let phase = TAU * index as f32 / STRIDES as f32;
            let stride = if braced { 0.19 } else { phase.sin() };
            let bob = if braced { -0.06 } else { -0.055 * stride.abs() };
            let body =
                Mat4::from_translation(Vec3::Y * bob) * Mat4::from_rotation_z(stride * 0.042);
            pose.attach(&suit, body);
            for (sign, arm, leg) in &limbs {
                let swing = sign * stride;
                let raise = if braced {
                    0.
                } else {
                    (phase.cos() * sign).max(0.) * 0.18
                };
                let hip = Mat4::from_translation(vec3(sign * 0.165, 0.84 + raise, 0.));
                let shoulder = Mat4::from_translation(vec3(sign * 0.425, 1.55, 0.02));
                let bend = if braced {
                    if index == STRIDES {
                        -0.49
                    } else {
                        -0.78
                    }
                } else {
                    -swing * 0.63
                };
                pose.attach(leg, body * hip * Mat4::from_rotation_x(swing * 0.59));
                pose.attach(arm, body * shoulder * Mat4::from_rotation_x(bend));
            }
            Mesh::new(pose)
        });
        Self { poses }
    }
    unsafe fn draw(&self, lights: &mut Lighting, view: &View, unit: &Drone) {
        let frame = if unit.charge > 0.34 {
            STRIDES + usize::from(unit.charge > 0.71)
        } else {
            (unit.gait * STRIDES as f32 / TAU).round() as usize % STRIDES
        };
        let matrix = view.clip * transform(unit.pos - Vec3::Y * 1.18, unit.heading, 1.);
        lights.draw(
            &self.poses[frame],
            matrix,
            unit.heading,
            unit.flash.powi(3) * 0.67,
            Layer::Scene,
        );
    }
}

pub struct Scene {
    scenery_scroll: f32,
    last_tick: f32,
    lighting: Lighting,
    place: Locale,
    pilot: Mesh,
    scarf: Mesh,
    emitter: Mesh,
    charges: [Mesh; 3],
    drones: [Mesh; 3],
    capsule: Mesh,
    courier: Mesh,
    badges: [Mesh; 3],
    infantry: Infantry,
    doors: [Mesh; 2],
    lock: Mesh,
    surface: rl::RenderTexture2D,
    lite: bool,
}
impl Drop for Scene {
    fn drop(&mut self) {
        unsafe { rl::UnloadRenderTexture(self.surface) }
    }
}

struct View {
    clip: Mat4,
    size: Vec2,
}
impl View {
    fn project(&self, pos: Vec3) -> Option<Vec2> {
        let clip = self.clip * pos.extend(1.);
        if clip.w < 0.08 {
            return None;
        }
        Some((clip.truncate().truncate() * vec2(0.5, -0.5) / clip.w + Vec2::splat(0.5)) * self.size)
    }
    fn visible(&self, pos: Vec3, radius: f32) -> bool {
        let clip = self.clip * pos.extend(1.);
        clip.w > -radius
            && clip.w < 61. + radius
            && clip.x.abs() < clip.w + radius * 2.3
            && clip.y.abs() < clip.w + radius * 2.3
    }
    unsafe fn strip(&self, center: Vec3, half: Vec3, tone: u32, width: f32, opacity: u8) {
        if let (Some(start), Some(end)) = (self.project(center - half), self.project(center + half))
        {
            rl::DrawLineEx(pt(start), pt(end), width, tint(tone, opacity));
        }
    }
}
fn transform(pos: Vec3, yaw: f32, size: f32) -> Mat4 {
    Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(yaw), pos)
}

impl Scene {
    pub unsafe fn new(lite: bool) -> Self {
        Self {
            scenery_scroll: 0.,
            last_tick: 0.,
            lighting: Lighting::load(),
            place: Locale::load(0),
            pilot: Mesh::new(models::pilot()),
            scarf: Mesh::new(models::tails()),
            emitter: Mesh::new(models::emitter()),
            charges: std::array::from_fn(|index| Mesh::new(models::charge(index))),
            drones: std::array::from_fn(|kind| Mesh::new(models::drone(kind))),
            capsule: Mesh::new(models::capsule()),
            courier: Mesh::new(arcade::courier()),
            badges: std::array::from_fn(|index| Mesh::new(arcade::badge(index))),
            infantry: Infantry::new(),
            doors: [-1., 1.].map(|side| Mesh::new(bulkhead::door(side))),
            lock: Mesh::new(bulkhead::lock()),
            surface: rl::LoadRenderTexture(448, 336),
            lite,
        }
    }
    pub unsafe fn render(
        &mut self,
        game: &Game,
        motion: &Motion,
        portrait: bool,
        exhibition: bool,
        impact: bool,
    ) -> Cost {
        let stage = game.stage;
        if self.place.index != stage {
            self.place = Locale::load(stage)
        }
        let width = rl::GetScreenWidth().max(1);
        let height = rl::GetScreenHeight().max(1);
        let aspect = (width as f32 / height as f32).clamp(0.6, 3.0);
        let target_height = if self.lite {
            336.min((460. / aspect) as i32)
        } else {
            height.min(900)
        };
        let target_width = (aspect * target_height as f32).round() as i32;
        if self.surface.texture.width != target_width
            || self.surface.texture.height != target_height
        {
            rl::UnloadRenderTexture(self.surface);
            self.surface = rl::LoadRenderTexture(target_width, target_height);
            assert!(self.surface.id > 0);
            rl::SetTextureFilter(self.surface.texture, 1);
        }
        let size = vec2(target_width as f32, target_height as f32);
        let time = motion.seconds;
        let player = game.player;
        let shake = if impact { motion.shake } else { 0. };
        let stride = (player.vel.x.hypot(player.vel.z) * 0.14).min(1.) * (time * 12.).sin();
        let recoil = if impact { motion.recoil } else { 0. };
        let mut eye = player.eye();
        eye.y += if impact {
            stride * 0.035 - motion.landed * 0.09
        } else {
            0.
        };
        let mut direction = player.forward()
            + vec3(
                (time * 117.).sin() * shake * 0.014,
                recoil * 0.008 + (time * 143.).cos() * shake * 0.015,
                0.,
            );
        if portrait {
            eye = vec3(0., 1.6, 3.);
            direction = vec3(0., -0.075, -1.)
        }
        let projection =
            Mat4::perspective_rh((62. + recoil * 1.25f32).to_radians(), aspect, 0.045, 260.);
        let camera = Mat4::look_to_rh(eye, direction.normalize(), Vec3::Y);
        let fixed = projection * Mat4::look_to_rh(Vec3::ZERO, direction.normalize(), Vec3::Y);
        let view = View {
            clip: projection * camera,
            size,
        };
        let [top, haze, lower] = world::colors(stage);
        let horizon =
            (target_height as f32 * (0.5 + direction.y * 0.83)).clamp(1., size.y - 1.) as i32;
        rl::BeginTextureMode(self.surface);
        rl::ClearBackground(tint(haze, 255));
        if !portrait && game.leaving() {
            if let Some(flight) = &self.place.extraction {
                flight.draw(&mut self.lighting, game.phase_time, aspect, size);
                return self.present(size, width, height);
            }
        }
        rl::DrawRectangleGradientV(0, 0, target_width, horizon, tint(top, 255), tint(haze, 255));
        rl::DrawRectangleGradientV(
            0,
            horizon,
            target_width,
            target_height - horizon,
            tint(haze, 255),
            tint(lower, 255),
        );
        rl::rlDrawRenderBatchActive();
        rl::rlEnableDepthTest();
        rl::rlDisableBackfaceCulling();
        let light = &mut self.lighting;
        light.cost = Cost::default();
        light.fog = rgb(haze);
        rl::rlEnableShader(light.shader.id);
        let place = &self.place;
        light.draw(&place.sky, fixed, 0., 0., Layer::Backdrop);
        clear_distant_depth();
        let speed = match stage {
            0 if !game.bridge.swimming && game.bridge.lift.is_none() => 11.,
            0 => 0.77,
            3 => 14.,
            _ => 0.,
        };
        let delta = time - self.last_tick;
        self.scenery_scroll = if (0.0..=0.2).contains(&delta) {
            (self.scenery_scroll + speed * delta).rem_euclid(48.)
        } else {
            (time * speed).rem_euclid(48.)
        };
        let travel = self.scenery_scroll;
        self.last_tick = time;
        let repeat = (eye.z - travel + 24.).div_euclid(48.) * 48. + travel;
        for step in -1..=1 {
            let center = repeat + step as f32 * 48.;
            if (center - eye.z) * direction.z < -27. && direction.x.abs() < 0.67 {
                continue;
            }
            let elevation = if portrait {
                0.
            } else {
                let height = game.platforms[usize::from(game.deck > 0)].center.y;
                if stage == 2 {
                    height - (height * 0.36).sin() * 3.2
                } else if stage == 4 {
                    height * 0.94
                } else {
                    height * 0.86
                }
            };
            let wide = if stage == 3 || stage == 4 { 1.55 } else { 1. };
            let surrounds = Mat4::from_translation(vec3(0., elevation, center))
                * Mat4::from_scale(vec3(wide, 1., 1.));
            light.draw(&place.side, view.clip * surrounds, 0., 0., Layer::Scene);
        }
        if let (Some(sheet), Some(level)) = (&place.flood, game.water) {
            light.draw(
                sheet,
                view.clip * Mat4::from_translation(vec3(time.sin(), level, eye.z)),
                0.,
                0.,
                Layer::Scene,
            );
        }
        if portrait {
            for section in 0..4 {
                light.draw(
                    &place.floor,
                    view.clip * Mat4::from_translation(Vec3::NEG_Z * 12. * section as f32),
                    0.,
                    0.,
                    Layer::Scene,
                );
            }
            let yaw = -0.38 + 0.12 * (time * 0.83).sin();
            let position = vec3(0.71 * aspect, -0.38 + 0.017 * (time * 2.5).sin(), 0.67);
            light.draw(
                &self.pilot,
                view.clip * transform(position, yaw, 1.17),
                yaw,
                0.,
                Layer::Scene,
            );
            let collar = Mat4::from_translation(models::SCARF_KNOT.into());
            let wind = Mat4::from_rotation_z(0.09 * (time * 5.7).sin() - 0.1)
                * Mat4::from_rotation_y((time * 3.4).sin() * 0.16);
            light.draw(
                &self.scarf,
                view.clip * transform(position, yaw, 1.17) * collar * wind,
                yaw,
                0.,
                Layer::Scene,
            );
            let badge = vec3(0.24 * aspect, 0.68 + 0.09 * (time * 2.).sin(), 0.9);
            light.draw(
                &self.capsule,
                view.clip * transform(badge, time.sin() * 0.45, 0.37),
                time.sin() * 0.45,
                0.,
                Layer::Scene,
            );
        } else {
            for platform in &game.platforms {
                if !platform.active
                    || game.replace_floor(platform.index)
                    || !view.visible(platform.center, platform.depth.max(platform.width) * 0.68)
                {
                    continue;
                }
                let matrix = Mat4::from_scale_rotation_translation(
                    vec3(platform.width / 10., 1., platform.depth / 12.),
                    Quat::IDENTITY,
                    platform.center,
                );
                light.draw(&place.floor, view.clip * matrix, 0., 0., Layer::Scene);
            }
            place.chapter.draw(light, &view, game, motion);
            if let Some(boxed) = game.courier.filter(|flight| view.visible(flight.pos, 2.)) {
                let delta = eye - boxed.pos;
                let yaw = delta.x.atan2(delta.z);
                let body = view.clip
                    * transform(boxed.pos, yaw, 1.)
                    * Mat4::from_rotation_z((time * 4.).sin() * 0.09);
                light.draw(&self.courier, body, yaw, 0., Layer::Scene);
            }
            for pickup in &game.pickups {
                if view.visible(*pickup, 0.8) {
                    let position = *pickup + Vec3::Y * (0.09 * (time * 4.).sin());
                    let delta = eye - position;
                    let yaw = delta.x.atan2(delta.z) + 0.24 * (time * 4.).sin();
                    let size = (position.distance(eye) * 0.178).clamp(0.26, 0.91);
                    light.draw(
                        &self.badges[game.pickup_power.model()],
                        view.clip
                            * transform(position, yaw, size)
                            * Mat4::from_rotation_z((time * 4.).sin() * 0.09),
                        yaw,
                        0.,
                        Layer::Scene,
                    );
                }
            }
            if let Some((position, age)) = motion.breach {
                for (index, side) in [-1., 1.].into_iter().enumerate() {
                    let blow = vec3(side * age * 10., age * (2. - age * 16.), 0.);
                    let turn = Mat4::from_rotation_z(-side * age * 0.76);
                    light.draw(
                        &self.doors[index],
                        view.clip * Mat4::from_translation(position + blow) * turn,
                        0.,
                        (1. - age * 7.).max(0.),
                        Layer::Scene,
                    );
                }
            }
            for drone in &game.drones {
                if drone.kind >= 5 || (stage == 7 && drone.kind <= 3) {
                    continue;
                }
                if drone.kind == 4 {
                    let rise = (1. - drone.age * 2.4).max(0.).powi(2);
                    let gate = view.clip * Mat4::from_translation(drone.pos - Vec3::Y * rise * 6.5);
                    for panel in &self.doors {
                        light.draw(panel, gate, 0., drone.flash * 0.075, Layer::Scene);
                    }
                    let spin = Mat4::from_rotation_z(time * 0.88);
                    light.draw(
                        &self.lock,
                        gate * spin,
                        0.,
                        drone.flash.powi(3) * 0.7,
                        Layer::Scene,
                    );
                    continue;
                }
                if !view.visible(drone.pos, 1.15) {
                    continue;
                }
                if drone.kind == 3 {
                    self.infantry.draw(light, &view, drone);
                    continue;
                }
                let delta = eye - drone.pos;
                let yaw = delta.x.atan2(delta.z);
                let bank = (time * 3.5 + drone.pos.x).sin() * 0.18;
                light.draw(
                    &self.drones[drone.kind],
                    view.clip * transform(drone.pos, yaw, 1.24) * Mat4::from_rotation_z(bank),
                    yaw,
                    drone.flash.powi(3) * 0.6,
                    Layer::Scene,
                );
            }
            if let Some(boss) = game.boss {
                let delta = eye - boss.pos;
                let yaw = delta.x.atan2(delta.z);
                let rise = boss.rise.clamp(0., 1.);
                let collapse = if game.phase == Phase::Clear {
                    (game.phase_time * 1.75).min(1.)
                } else {
                    0.
                };
                let bulk = [2.18, 1.94, 1.73, 1.9, 1.38, 1.93, 1.93, 2.14][stage];
                for part in 0..if stage == 0 || stage == 3 { 12 } else { 6 } {
                    let ratio = part as f32 / 12.;
                    let angle = ratio * TAU + time * 0.57;
                    let offset = match stage {
                        0 | 3 => vec3(
                            2. + 4. * (ratio * PI).sin(),
                            (ratio * TAU + time * 0.85).sin() * 2.05,
                            -1. - ratio * 12.,
                        ),
                        1 | 5 => vec3(
                            if part % 2 == 0 { -3.6 } else { 3.6 },
                            -1.6 + (part / 2) as f32 * 1.6 + angle.sin(),
                            -1. - ratio * 4.,
                        ),
                        6 => vec3((part as f32 - 2.5) * 1.75, 1.4 + angle.sin(), -3.),
                        _ => vec3((angle * 2.).cos() * 3.75, (angle * 2.).sin() * 3.75, -1.1),
                    };
                    let lifted = (offset * bulk).lerp(vec3(0., -2., -ratio * 18.), 1. - rise);
                    let drift = vec3(
                        angle.sin() * 15.,
                        angle.cos() * 12. - collapse * 9.,
                        ratio * 3.,
                    ) * collapse;
                    let position = boss.pos + Quat::from_rotation_y(yaw) * lifted + drift;
                    let part_matrix = transform(position, yaw, (1. - ratio * 0.38) * 0.91 * bulk)
                        * Mat4::from_rotation_z(angle * 0.25);
                    light.draw(
                        &place.part,
                        view.clip * part_matrix,
                        yaw,
                        boss.flash.powi(3) * 0.12,
                        Layer::Scene,
                    );
                }
                if let Some(twin) = boss.twin {
                    light.draw(
                        &place.boss,
                        view.clip * transform(twin, yaw, bulk * 0.85),
                        yaw,
                        0.,
                        Layer::Scene,
                    );
                }
                let tilt = match stage {
                    2 => time * 0.43,
                    3 => time * 1.23,
                    _ => (time * 1.85).sin() * 0.055,
                };
                light.draw(
                    &place.boss,
                    view.clip
                        * transform(boss.pos, yaw, bulk * (1. - collapse.powi(2)))
                        * Mat4::from_rotation_z(tilt),
                    yaw,
                    boss.flash.powi(3) * 0.37 + collapse,
                    Layer::Scene,
                );
            }
            if !exhibition {
                finish_geometry();
                field_effects(&view, game, motion);
                rl::rlDrawRenderBatchActive();
                rl::rlEnableDepthTest();
                rl::rlDisableBackfaceCulling();
                rl::rlEnableShader(light.shader.id);
                let tumble = if impact {
                    (motion.leap * PI / 0.78).sin()
                } else {
                    0.
                };
                let submerged = if game.bridge.swimming {
                    0.07 + 0.08 * player.duck
                } else {
                    0.
                };
                let wrist = vec3(
                    0.35 + stride * 0.018,
                    -0.33 + recoil * 0.026 + stride.abs() * 0.017 - tumble * 0.046 - submerged,
                    -0.24 + recoil * 0.074,
                );
                let arm = Mat4::from_translation(wrist)
                    * Mat4::from_rotation_y(0.12)
                    * Mat4::from_rotation_x(0.062 + recoil * 0.09)
                    * Mat4::from_rotation_z(tumble * 0.42);
                light.draw(
                    &self.emitter,
                    projection * arm,
                    0.,
                    motion.recoil * 0.16,
                    Layer::Near,
                );
                let tip = (projection * arm).project_point3(Vec3::NEG_Z);
                if player.spread > 0. {
                    light.draw(
                        &self.charges[player.power.model()],
                        projection * arm,
                        0.,
                        motion.recoil * 0.32,
                        Layer::Near,
                    );
                }
                let muzzle = (tip.truncate() * vec2(0.5, -0.5) + Vec2::splat(0.5)) * view.size;
                finish_geometry();
                impact_effects(&view, game, motion, muzzle);
                if game.bridge.swimming {
                    river_effects(size, player.duck, time);
                }
            }
        }
        if portrait || exhibition {
            finish_geometry();
        }
        self.present(size, width, height)
    }

    unsafe fn present(&self, size: Vec2, width: i32, height: i32) -> Cost {
        rl::EndTextureMode();
        rl::DrawTexturePro(
            self.surface.texture,
            rect(0., 0., size.x, -size.y),
            rect(0., 0., width as f32, height as f32),
            pt(Vec2::ZERO),
            0.,
            tint(0xffffff, 255),
        );
        self.lighting.cost
    }
}

unsafe fn clear_distant_depth() {
    #[cfg(target_os = "emscripten")]
    {
        unsafe extern "C" {
            fn glClear(mask: u32);
        }
        const GL_DEPTH_BUFFER_BIT: u32 = 0x0100;
        glClear(GL_DEPTH_BUFFER_BIT);
    }
}

unsafe fn finish_geometry() {
    rl::rlDisableVertexArray();
    rl::rlDisableVertexBuffer();
    rl::rlDisableShader();
    rl::rlDisableDepthTest();
    rl::rlEnableBackfaceCulling();
}

unsafe fn dot(pos: Vec2, size: f32, color: u32, alpha: u8) {
    rl::DrawCircleSector(pt(pos), size, 0., 360., 8, tint(color, alpha));
}
unsafe fn river_effects(size: Vec2, dive: f32, time: f32) {
    let scale = size.y / 480.;
    let depth = (dive * 1.6 - 0.45).clamp(0., 1.);
    if depth > 0. {
        rl::DrawRectangleGradientV(
            0,
            0,
            size.x as i32,
            size.y as i32,
            tint(0x47ebfe, (depth * 48.) as u8),
            tint(0x032556, (depth * 140.) as u8),
        );
    }
    for index in 1..=16 {
        let seed = index as f32;
        let radius = (1.7 + seed % 4.) * scale;
        let progress = (seed * 0.371 + time * (0.25 + seed % 3. * 0.05)).fract();
        let across = if index % 2 == 0 { 0.06 } else { 0.8 };
        let pos = vec2(
            (across + 0.04 * (seed % 4.4)) * size.x + scale * 9. * (time * 4. + seed).cos(),
            size.y * (1. - progress * (depth * 0.68 + 0.32)),
        );
        rl::DrawRing(
            pt(pos),
            radius * 0.67,
            radius,
            0.,
            360.,
            8,
            tint(0xd5ffff, ((1. - progress) * 176.) as u8),
        );
    }
}

unsafe fn field_effects(view: &View, game: &Game, motion: &Motion) {
    let scale = view.size.y / 480.;
    let eye = game.player.eye();
    if game.stage == 3 {
        for index in 1..=64 {
            let seed = index as f32;
            let layer = 0.32 + (seed * 0.613).fract();
            let across = (seed * 0.758 - motion.seconds * 0.16 * layer - game.player.yaw * 0.64)
                .rem_euclid(1.);
            let height = (seed * 0.913 + motion.seconds * 0.24 * layer + game.player.pitch * 0.68)
                .rem_euclid(1.);
            let tail = scale * layer;
            let from = view.size * vec2(across, height);
            rl::DrawLineEx(
                pt(from),
                pt(from + vec2(-3., 3.8) * tail),
                tail * 2.,
                tint(0xeaffff, 175),
            );
        }
    }
    for surface in &game.platforms {
        if let Some(mark) = surface.mark {
            if game.locked && surface.index != game.deck {
                continue;
            }
            let mut previous = mark + Vec3::X;
            let color = if game.plate { GOLD } else { ICE };
            for side in 1..=16 {
                let angle = TAU * side as f32 / 16.;
                let next = mark + vec3(angle.cos(), 0.055, angle.sin());
                view.strip(
                    (previous + next) * 0.5,
                    (previous - next) * 0.5,
                    color,
                    3. * scale,
                    242,
                );
                previous = next;
            }
        }
    }
    for stripe in &game.stripes {
        let span = Vec3::X * stripe.width * 0.5;
        let pulse = if stripe.eta <= 0. {
            255
        } else {
            (100. + (1. - stripe.eta / stripe.duration) * 100. + (motion.seconds * 25.).sin() * 48.)
                as u8
        };
        for index in 0..24 {
            let pos = stripe.center + vec3(0., 0.035, (index as f32 / 24. - 0.5) * stripe.depth);
            view.strip(
                pos,
                span,
                if stripe.eta <= 0. { GOLD } else { FIRE },
                scale * 5.,
                pulse,
            );
        }
    }
    for wave in &game.waves {
        let half = Vec3::X * (wave.width * 0.5);
        let tone = if wave.high { 0xbf50ff } else { FIRE };
        let thickness = scale * (85. / wave.pos.distance(eye).max(1.)).clamp(4., 38.);
        let floor = game.platforms[usize::from(game.deck > 0)].center.y;
        view.strip(wave.pos.with_y(floor + 0.05), half, NAVY, thickness, 120);
        view.strip(wave.pos, half, tone, thickness * 1.7, 112);
        view.strip(wave.pos, half, tone, thickness, 255);
        view.strip(wave.pos, half, PAPER, thickness * 0.4, 255);
    }
    if let Some(courier) = game.courier {
        let color = courier.power.color();
        let edge = 1.12 + 0.09 * (motion.seconds * 6.).sin();
        for sign in [-1., 1.] {
            let wing = courier.pos + vec3(0.78 * sign, 0., 0.);
            if let (Some(start), Some(end)) = (
                view.project(wing + Vec3::Y * edge),
                view.project(wing + Vec3::Y * (edge + 0.3)),
            ) {
                let middle = (start + end) * 0.5;
                let slope = vec2(sign * 0.5, 0.) * (end - start).length();
                rl::DrawLineEx(pt(middle + slope), pt(start), scale * 2.5, tint(color, 240));
            }
        }
    }
    for item in &game.pickups {
        if let Some(center) = view.project(*item) {
            let size = view.size.y * (0.8 / eye.distance(*item).max(5.));
            for spark in 0..6 {
                let turn = motion.seconds * 2.2 + spark as f32 * TAU / 6.;
                let delta = Vec2::from_angle(turn) * vec2(1.03, 0.72) * size;
                let accent = if spark % 2 == 0 {
                    PAPER
                } else {
                    game.pickup_power.color()
                };
                let width = scale * (1.2 + 0.8 * (turn * 5.).cos());
                rl::DrawLineEx(
                    pt(center + delta - Vec2::Y * width * 2.5),
                    pt(center + delta + Vec2::Y * width * 2.5),
                    width,
                    tint(accent, 224),
                );
                rl::DrawLineEx(
                    pt(center + delta - Vec2::X * width * 2.),
                    pt(center + delta + Vec2::X * width * 2.),
                    width,
                    tint(accent, 224),
                );
            }
        }
    }
    for drone in &game.drones {
        if drone.charge > 0. {
            if let Some(pos) = view.project(drone.pos) {
                let size = (0.4 + drone.charge) * 8. * scale;
                dot(pos, size * 2., FIRE, 98);
                dot(pos, size, GOLD, 234);
                dot(pos, size * 0.6, PAPER, 255);
            }
        }
    }
    for orb in &game.projectiles {
        if let Some(center) = view.project(orb.pos) {
            let width =
                (orb.radius * view.size.y / eye.distance(orb.pos)).clamp(3. * scale, 44. * scale);
            if let Some(end) = view.project(orb.pos - orb.vel * 0.064) {
                rl::DrawLineEx(pt(center), pt(end), width * 1.36, tint(FIRE, 168));
            }
            dot(center, width * 1.75, FIRE, 105);
            dot(center, width * 1.1, FIRE, 255);
            dot(center, width * 0.78, GOLD, 255);
            dot(center, width * 0.48, 0xffffee, 255);
        }
    }
}

unsafe fn impact_effects(view: &View, game: &Game, motion: &Motion, muzzle: Vec2) {
    let scale = view.size.y / 480.;
    let enhanced = game.player.spread > 0.;
    let power = game.player.power;
    let color = if enhanced { power.color() } else { GOLD };
    for beam in &game.tracers {
        if let Some(end) = view.project(beam.end) {
            let fade = (beam.life * 15.).min(1.);
            if beam.start.distance_squared(beam.end) < 0.01 {
                continue;
            }
            if enhanced && power == Power::Laser {
                let thickness = scale * (0.55 + fade * 0.45);
                rl::DrawLineEx(pt(muzzle), pt(end), thickness * 17., tint(color, 80));
                rl::DrawLineEx(pt(muzzle), pt(end), thickness * 9., tint(color, 245));
                rl::DrawLineEx(pt(muzzle), pt(end), thickness * 3., tint(PAPER, 255));
                dot(end, thickness * 10., color, 164);
                dot(end, thickness * 6., PAPER, 255);
            } else {
                let front = muzzle.lerp(end, 1. - fade * 0.56);
                let start = muzzle.lerp(end, 1. - fade);
                let weight = if enhanced && power == Power::Spread {
                    1.3
                } else {
                    1.
                };
                let radius = scale * weight * (2.5 + fade * 3.6);
                rl::DrawLineEx(pt(start), pt(front), radius * 1.3, tint(color, 139));
                rl::DrawLineEx(pt(start), pt(front), radius * 0.54, tint(PAPER, 226));
                dot(front, radius * 1.48, color, 118);
                dot(front, radius, color, 252);
                dot(front, radius * 0.52, 0xffffff, 255);
                dot(end, 2.6 * scale, color, 236);
            }
        }
    }
    if motion.recoil > 0.34 {
        let power = scale * motion.recoil;
        dot(muzzle, 38. * power, color, 72);
        dot(muzzle, 18. * power, color, 156);
        for ray in 0..5 {
            let heading = ray as f32 * TAU / 5. + game.time * 40.;
            let end = muzzle + Vec2::from_angle(heading) * power * (22. + ray as f32 * 4.);
            rl::DrawLineEx(pt(muzzle), pt(end), power * 4., tint(PAPER, 242));
        }
        dot(muzzle, 10. * power, 0xffffff, 255);
    }
    for spark in &motion.sparks {
        if let (Some(start), Some(end)) = (
            view.project(spark.pos),
            view.project(spark.pos - spark.velocity * 0.036),
        ) {
            let strength = 1. - spark.age / spark.duration;
            rl::DrawLineEx(
                pt(start),
                pt(end),
                scale * (1. + strength * 3.),
                tint(spark.color, (strength * 255.) as u8),
            );
        }
    }
    for burst in &motion.rings {
        if let Some(center) = view.project(burst.pos) {
            let age = burst.age / 0.32;
            let radius = (view.size.y * 1.36 / game.player.eye().distance(burst.pos).max(4.))
                .clamp(19. * scale, 85. * scale);
            let expanding = radius * (1. - (1. - age).powi(3));
            let strength = 1. - age;
            if age < 0.54 {
                let halo = radius * (1. - age * 1.85);
                dot(center, halo * 0.82, FIRE, 168);
                dot(center, halo * 0.55, burst.color, 247);
                dot(center, halo * 0.31, 0xffffff, 255);
            }
            rl::DrawRing(
                pt(center),
                expanding * 0.89,
                expanding,
                0.,
                360.,
                16,
                tint(burst.color, (strength * 240.) as u8),
            );
            for shard in 0..7 {
                let dir = Vec2::from_angle(shard as f32 * TAU / 7. + burst.pos.x);
                let outer = expanding * (1.24 + (shard % 3) as f32 * 0.13);
                rl::DrawLineEx(
                    pt(center + dir * expanding),
                    pt(center + dir * outer),
                    scale * strength * 5.,
                    tint(
                        if shard % 2 == 0 { FIRE } else { PAPER },
                        (strength * 253.) as u8,
                    ),
                );
            }
        }
    }
    if motion.restored > 1.05 {
        let age = (1.6 - motion.restored) / 0.55;
        let middle = view.size * 0.5;
        let radius = (0.2 + age * 0.55) * view.size.y;
        rl::DrawRing(
            pt(middle),
            radius - 6. * scale,
            radius,
            0.,
            360.,
            48,
            tint(ICE, ((1. - age) * 188.) as u8),
        );
    }
    if game.phase == Phase::Clear {
        if let Some(center) = game.boss.and_then(|boss| view.project(boss.pos)) {
            let age = game.phase_time;
            if age < 0.6 {
                for (speed, color) in [(0.9, GOLD), (1.3, PAPER)] {
                    let radius = (age * speed + 0.04) * view.size.y;
                    rl::DrawRing(
                        pt(center),
                        radius * 0.96,
                        radius,
                        0.,
                        360.,
                        40,
                        tint(color, ((0.6 - age) * 360.) as u8),
                    );
                }
            }
        }
    }
    if game.phase == Phase::Clear || game.phase == Phase::Rise {
        let flash = (1. - game.phase_time * 3.).max(0.);
        if flash > 0. {
            rl::DrawRectangle(
                0,
                0,
                view.size.x as i32,
                view.size.y as i32,
                tint(PAPER, (flash * 170.) as u8),
            );
        }
    }
}
