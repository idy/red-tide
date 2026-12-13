use crate::{
    game::{EventKind, Game, Phase},
    mesh::{rgb, Geo, Mesh},
    models, world,
};
use glam::{vec2, vec3, Mat4, Quat, Vec2, Vec3};
use raylib_sys as rl;
use std::f32::consts::{PI, TAU};
use std::ffi::CString;

pub const PAPER: u32 = 0xfff2cf;
pub const NAVY: u32 = 0x0c1324;
pub const ICE: u32 = 0x43ffe2;
pub const FIRE: u32 = 0xff4627;
pub const GOLD: u32 = 0xffcf51;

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
impl Motion {
    pub fn tick(&mut self, dt: f32) {
        self.seconds += dt;
        self.recoil *= (-dt * 21.).exp();
        self.shake *= (-dt * 17.).exp();
        self.landed *= (-dt * 12.).exp();
        for timer in [
            &mut self.hit,
            &mut self.hurt,
            &mut self.picked,
            &mut self.stopped,
            &mut self.checkpoint,
        ] {
            *timer = (*timer - dt).max(0.);
        }
        for spark in &mut self.sparks {
            spark.age += dt;
            spark.pos += spark.velocity * dt;
            spark.velocity.y -= 12. * dt;
        }
        self.sparks.retain(|spark| spark.age < spark.duration);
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
                self.shake = 0.72;
                self.stopped = 0.038;
                self.hit = 0.22;
                (24, FIRE, 7.5)
            }
            Hurt => {
                self.shake = 1.;
                self.hurt = 0.4;
                self.stopped = 0.055;
                return;
            }
            Pickup => {
                self.picked = 1.4;
                (17, ICE, 4.)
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

pub struct Scene {
    lighting: Lighting,
    place: Locale,
    pilot: Mesh,
    emitter: Mesh,
    drones: [Mesh; 3],
    capsule: Mesh,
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
            lighting: Lighting::load(),
            place: Locale::load(0),
            pilot: Mesh::new(models::pilot()),
            emitter: Mesh::new(models::emitter()),
            drones: std::array::from_fn(|kind| Mesh::new(models::drone(kind))),
            capsule: Mesh::new(models::capsule()),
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
        let travel = if stage == 0 { time * 11. } else { 0. };
        let repeat = (eye.z - travel + 24.).div_euclid(48.) * 48. + travel;
        for step in -1..=1 {
            let center = repeat + step as f32 * 48.;
            if (center - eye.z) * direction.z < -27. && direction.x.abs() < 0.67 {
                continue;
            }
            let elevation = if portrait {
                0.
            } else {
                game.platforms[usize::from(game.deck > 0)].center.y * 0.86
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
            let drone = vec3(0.19 * aspect, 1.81 + (time * 2.).sin() * 0.14, -0.53);
            light.draw(
                &self.drones[0],
                view.clip * transform(drone, time.sin() * 0.26, 0.54),
                0.,
                0.,
                Layer::Scene,
            );
        } else {
            for platform in &game.platforms {
                if !platform.active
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
            for pickup in &game.pickups {
                if view.visible(*pickup, 0.8) {
                    let position = *pickup + Vec3::Y * (0.09 * (time * 4.).sin());
                    light.draw(
                        &self.capsule,
                        view.clip * transform(position, time * 2., 1.),
                        time * 2.,
                        0.,
                        Layer::Scene,
                    );
                }
            }
            for drone in &game.drones {
                if !view.visible(drone.pos, 1.15) {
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
                let wrist = vec3(
                    0.35 + stride * 0.018,
                    -0.33 + recoil * 0.026 + stride.abs() * 0.017,
                    -0.24 + recoil * 0.074,
                );
                let arm = Mat4::from_translation(wrist)
                    * Mat4::from_rotation_y(0.12)
                    * Mat4::from_rotation_x(0.062 + recoil * 0.09);
                light.draw(
                    &self.emitter,
                    projection * arm,
                    0.,
                    motion.recoil * 0.16,
                    Layer::Near,
                );
                let tip = (projection * arm).project_point3(Vec3::NEG_Z);
                let muzzle = (tip.truncate() * vec2(0.5, -0.5) + Vec2::splat(0.5)) * view.size;
                finish_geometry();
                impact_effects(&view, game, motion, muzzle);
            }
        }
        if portrait || exhibition {
            finish_geometry();
        }
        rl::EndTextureMode();
        rl::DrawTexturePro(
            self.surface.texture,
            rect(0., 0., size.x, -size.y),
            rect(0., 0., width as f32, height as f32),
            pt(Vec2::ZERO),
            0.,
            tint(0xffffff, 255),
        );
        light.cost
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
unsafe fn field_effects(view: &View, game: &Game, motion: &Motion) {
    let scale = view.size.y / 480.;
    let eye = game.player.eye();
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
    let spread = game.player.spread > 0.;
    let color = if spread { ICE } else { GOLD };
    for beam in &game.tracers {
        if let Some(end) = view.project(beam.end) {
            let fade = (beam.life * 15.).min(1.);
            if beam.start.distance_squared(beam.end) < 0.01 {
                continue;
            }
            let start = muzzle.lerp(end, 1. - fade);
            rl::DrawLineEx(pt(start), pt(end), 5. * scale, tint(color, 154));
            rl::DrawLineEx(pt(start), pt(end), 2. * scale, tint(0xffffff, 246));
            dot(end, 4. * scale, color, 255);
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
