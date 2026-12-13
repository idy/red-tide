use super::*;

const SHELL: u32 = 0xe5e7d5;
const IRON: u32 = 0x2b3a58;
const SHADE: u32 = 0x52698a;
const VERMILION: u32 = 0xf63d22;
const CANOPY: u32 = 0x0e607f;

fn shuttle() -> Geo {
    let mut craft = Geo::new();
    for (front, back, radius, narrow, color) in [
        (-2.6, -2.12, 0.24, 0.84, VERMILION),
        (-2.12, -1.7, 0.84, 1.03, SHELL),
        (-1.7, -0.63, 1.03, 1.16, IRON),
        (-0.63, 0.95, 1.16, 1.12, SHELL),
        (0.95, 1.48, 1.12, 0.88, VERMILION),
        (1.48, 1.97, 0.88, 0.84, IRON),
        (1.97, 2.12, 0.75, 0.65, ICE),
    ] {
        craft.tube([0., 0., front], [0., 0., back], radius, narrow, 8, color);
    }
    craft.ell([0., 0.49, -1.19], [0.94, 0.86, 1.08], 9, 5, CANOPY);
    craft.ell([0., 0.88, -1.12], [0.82, 0.56, 0.87], 9, 4, 0x1b93ae);
    craft.box3([0., 1.17, -0.65], [0.12, 0.55, 1.21], SHELL);
    craft.box3([0., -0.86, -0.1], [1.61, 0.38, 3.1], IRON);
    craft.box3([0., 0.86, 0.63], [1.43, 0.47, 1.52], SHADE);
    for side in [-1., 1.] {
        let wing = side * 2.04;
        craft.block(
            [wing, 0.03, 0.28],
            [2.95, 0.45, 1.64],
            [0., -side * 0.24, 0.],
            SHELL,
        );
        craft.block(
            [wing, 0.04, 0.98],
            [2.95, 0.49, 0.38],
            [0., -side * 0.24, 0.],
            VERMILION,
        );
        craft.box3([side * 2.41, 0.11, 0.21], [0.38, 0.42, 1.65], VERMILION);
        craft.box3([side * 1.35, 0.18, 1.51], [0.51, 0.59, 2.13], IRON);
        craft.block(
            [side * 1.42, 0.98, 2.19],
            [0.2, 2.06, 0.98],
            [0.41, 0., -side * 0.11],
            VERMILION,
        );
        craft.block(
            [side * 1.52, 1.73, 2.51],
            [0.22, 0.22, 1.01],
            [0.41, 0., -side * 0.11],
            PAPER,
        );
        craft.box3([side * 1.38, 0.24, 2.59], [0.35, 0.34, 0.14], GOLD);
        craft.box3([side * 0.98, 0.27, 0.37], [0.35, 0.95, 1.48], VERMILION);
        craft.box3([side * 1.15, 0.31, 0.27], [0.072, 0.43, 0.92], NAVY);
        craft.box3([side * 1.19, 0.36, 0.23], [0.07, 0.26, 0.73], ICE);
        craft.box3([side * 0.72, -1.04, 0.22], [0.22, 0.44, 2.57], SHADE);
        for stripe in 0..3 {
            craft.block(
                [side * 1.28, 0.34, 0.84 + stripe as f32 * 0.23],
                [0.25, 0.37, 0.12],
                [0.2, 0., 0.],
                GOLD,
            );
        }
        craft.tube(
            [side * 1.39, -0.08, -1.17],
            [side * 1.39, -0.08, 0.66],
            0.34,
            0.5,
            8,
            IRON,
        );
        craft.tube(
            [side * 1.39, -0.08, -1.25],
            [side * 1.39, -0.08, -1.09],
            0.24,
            0.24,
            8,
            ICE,
        );
    }
    craft
}

fn fan() -> Geo {
    let mut housing = Geo::new();
    for (bottom, top, inner, outer, tint) in [
        (-0.57, -0.39, 0.56, 0.78, IRON),
        (-0.39, -0.25, 0.78, 0.83, GOLD),
        (-0.25, 0.36, 0.83, 0.89, VERMILION),
        (0.36, 0.45, 0.89, 0.86, SHELL),
        (0.45, 0.49, 0.72, 0.72, NAVY),
    ] {
        housing.tube([0., bottom, 0.], [0., top, 0.], inner, outer, 14, tint);
    }
    housing.tube([0., 0.48, 0.], [0., 0.72, 0.], 0.23, 0.11, 8, IRON);
    housing.tube([0., -0.61, 0.], [0., -0.54, 0.], 0.48, 0.53, 10, ICE);
    for index in 0..8 {
        let angle = TAU * index as f32 / 8.;
        housing.block(
            [0.43 * angle.cos(), 0.53, 0.43 * angle.sin()],
            [0.47, 0.052, 0.14],
            [0.25, -angle + 0.34, 0.],
            SHADE,
        );
    }
    housing
}

fn caldera() -> Geo {
    let mut land = Geo::new();
    land.tube([0., -4.5, 0.], [0., -0.15, 0.], 7., 6.3, 12, 0x332341);
    land.tube([0., -0.18, 0.], [0., 0., 0.], 6.3, 6., 12, 0x505372);
    for index in 0..44 {
        let angle = index as f32 * 2.4;
        let distance = 13. + ((index * 31) % 17) as f32;
        let peak = 1.2 + ((index * 23) % 11) as f32 * 0.46;
        let base = vec3(distance * angle.cos(), -8., distance * angle.sin());
        let end = base * vec3(1.15, 0., 1.15) + Vec3::Y * peak;
        land.tube(base.into(), end.into(), 4.65, 0.68, 5, 0x382046);
        land.tube(
            end.into(),
            (end + Vec3::Y * 0.69).into(),
            0.78,
            0.16,
            5,
            0xfd4162,
        );
    }
    for index in 0..24 {
        let angle = TAU * index as f32 / 24.;
        land.block(
            [angle.cos() * 5.28, 0.04, angle.sin() * 5.28],
            [0.37, 0.06, 0.92],
            [0., -angle, 0.],
            GOLD,
        );
    }
    for sign in [-1., 1.] {
        land.box3([sign * 1.88, 0.04, 0.], [0.31, 0.06, 6.75], PAPER);
    }
    land.box3([0., 0.04, 0.], [3.76, 0.06, 0.56], PAPER);
    land
}

pub(super) struct Flight {
    hull: Mesh,
    fan: Mesh,
    ground: Mesh,
    sky: Mesh,
    flare: Mesh,
    exhaust: Mesh,
}

fn ramp(value: f32) -> f32 {
    let progress = value.clamp(0., 1.);
    progress * progress * (3. - 2. * progress)
}

impl Flight {
    pub(super) unsafe fn load() -> Self {
        let mut fire = Geo::new();
        fire.ell([0.; 3], [1.; 3], 8, 5, FIRE);
        fire.ell([0.16, 0.22, 0.16], [0.9; 3], 7, 4, GOLD);
        let mut thrust = Geo::new();
        thrust.tube([0., -0.56, 0.], [0., -2.37, 0.], 0.44, 0.03, 8, ICE);
        thrust.tube([0., -0.56, 0.], [0., -1.53, 0.], 0.46, 0.26, 8, PAPER);
        Self {
            hull: Mesh::new(shuttle()),
            fan: Mesh::new(fan()),
            ground: Mesh::new(caldera()),
            sky: Mesh::new(world::horizon(6)),
            flare: Mesh::new(fire),
            exhaust: Mesh::new(thrust),
        }
    }

    pub(super) unsafe fn draw(&self, lights: &mut Lighting, seconds: f32, aspect: f32, size: Vec2) {
        let time = (seconds - 0.68).clamp(0., 6.1);
        let lift = ramp(time / 3.1);
        let push = (time - 2.1).max(0.);
        let cruise = ramp(push / 3.75);
        let pos = vec3(
            -1.9 * cruise,
            1.42 + lift * 6.3 + push * 1.85,
            -push * push * 2.7,
        );
        let axis = -1.4 + ramp(time / 5.4) * 1.76;
        let distance = 9.4 + 2. * lift + 19. * cruise;
        let eye = pos
            + vec3(
                axis.sin() * distance,
                1.55 + lift * 3.2 - 8.3 * cruise,
                axis.cos() * distance,
            );
        let look = pos - eye + Vec3::Y * (0.22 + 0.3 * cruise);
        let proj = Mat4::perspective_rh(0.91, aspect, 0.08, 230.);
        let clip = proj * Mat4::look_to_rh(eye, look.normalize(), Vec3::Y);
        let sky = proj * Mat4::look_to_rh(Vec3::ZERO, look.normalize(), Vec3::Y);
        rl::DrawRectangleGradientV(
            0,
            0,
            size.x as i32,
            size.y as i32,
            tint(0x246296, 255),
            tint(0xffba68, 255),
        );
        rl::rlDrawRenderBatchActive();
        rl::rlEnableDepthTest();
        rl::rlDisableBackfaceCulling();
        rl::rlEnableShader(lights.shader.id);
        lights.cost = Cost::default();
        lights.fog = rgb(0xfaa6a0);
        lights.draw(&self.sky, sky, 0., 0., Layer::Backdrop);
        clear_distant_depth();
        lights.draw(&self.ground, clip, 0., 0., Layer::Scene);
        let orientation = Mat4::from_rotation_z(-0.19 * (time * 1.6).sin() * lift)
            * Mat4::from_rotation_x(0.18 * cruise);
        let plane = clip * Mat4::from_translation(pos) * orientation;
        lights.draw(&self.hull, plane, 0., 0., Layer::Scene);
        for sign in [-1., 1.] {
            let socket = plane
                * Mat4::from_translation(vec3(3.19 * sign, 0., 0.71))
                * Mat4::from_rotation_x(-1.56 * ramp(push / 1.42));
            lights.draw(
                &self.fan,
                socket * Mat4::from_rotation_y(time * sign * 18.),
                0.,
                0.,
                Layer::Scene,
            );
            let flicker = 0.88 + 0.11 * (time * 63. + sign).sin();
            lights.draw(
                &self.exhaust,
                socket * Mat4::from_scale(vec3(1., flicker + cruise * 0.7, 1.)),
                0.,
                0.,
                Layer::Backdrop,
            );
        }
        for index in 0..9 {
            let angle = index as f32 * 2.39;
            let age = (time - 1.4 - index as f32 * 0.28).clamp(0., 1.6);
            if age <= 0. || age >= 1.6 {
                continue;
            }
            let origin = vec3(7. * angle.cos(), age * 3. - 1.7, 7. * angle.sin());
            let blast = clip * transform(origin, angle, (age * 1.96).sin() * 3.3);
            lights.draw(&self.flare, blast, angle, 0., Layer::Scene);
        }
        finish_geometry();
        if time < 0.39 {
            rl::DrawRectangle(
                0,
                0,
                size.x as i32,
                size.y as i32,
                tint(PAPER, ((1. - time / 0.39) * 255.) as u8),
            );
        }
    }
}
