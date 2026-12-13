use super::*;
use crate::game::bridge::{span, BOOM, LIFT, PANELS, WATER};

const IRON: u32 = 0x233651;
const RUST: u32 = 0xd33c26;
const BRASS: u32 = 0xff8b24;
const MINT: u32 = 0x7affcb;
const SIDES: [f32; 2] = [-1., 1.];

pub(super) struct Art {
    bays: [Mesh; 8],
    blaze: Mesh,
    torrent: Mesh,
    depths: Mesh,
    shoal: Mesh,
    wharf: Mesh,
    lift: Mesh,
}

fn strip(geo: &mut Geo, center: Vec3, across: Vec3, along: Vec3, color: u32) {
    let first = (across + along) * 0.5;
    let second = (across - along) * 0.5;
    geo.quad(
        (center - first).into(),
        (center + second).into(),
        (center + first).into(),
        (center - second).into(),
        color,
    );
}

fn chevron(geo: &mut Geo, center: Vec3, across: Vec3, ahead: Vec3, color: u32) {
    for sign in SIDES {
        let arm = across * sign - ahead * 0.55;
        strip(geo, center + arm * 0.5, arm * sign, ahead * 0.32, color);
    }
}

fn bay(arch: bool, alarm: bool, wreck: bool) -> Geo {
    let mut geo = Geo::new();
    let beam = if alarm { FIRE } else { BRASS };
    let lamp = if alarm { 0xff3515 } else { 0xffd55e };
    geo.box3([0., -0.38, 0.], [7.54, 0.72, 5.93], IRON);
    geo.box3([0., -0.86, 0.], [4.8, 0.28, 5.74], NAVY);
    let deck = |geo: &mut Geo, across, along, width, depth, color| {
        strip(
            geo,
            vec3(across, 0., along),
            Vec3::X * width,
            Vec3::NEG_Z * depth,
            color,
        );
    };
    deck(&mut geo, 0., 0., 3.8, 5.83, 0x35546a);
    for depth in [-1.8, -0.2, 1.4] {
        chevron(
            &mut geo,
            vec3(0., 0.015, depth),
            Vec3::X * 1.15,
            Vec3::NEG_Z,
            if alarm { GOLD } else { PAPER },
        );
    }
    for sign in SIDES {
        deck(&mut geo, 1.96 * sign, 0., 0.08, 5.81, 0xc4eaf1);
        deck(&mut geo, 2.6 * sign, 0., 1.05, 5.83, 0x7293a5);
        for step in 0..6 {
            let along = step as f32 * 0.9 - 2.25;
            strip(
                &mut geo,
                vec3(2.6 * sign, 0.018, along),
                vec3(0.83, 0., 0.25 * sign),
                Vec3::NEG_Z * 0.25,
                IRON,
            );
        }
        geo.box3([sign * 3.27, -0.18, 0.], [0.23, 0.48, 5.93], beam);
        if wreck && sign > 0. {
            geo.block(
                [3.89, -0.23, 1.46],
                [0.32, 0.56, 3.21],
                [-0.31, -0.17, 0.],
                RUST,
            );
            geo.block(
                [3.81, -0.04, -2.19],
                [0.35, 0.74, 1.53],
                [-0.23, 0.22, 0.],
                NAVY,
            );
            for spike in 0..5 {
                let along = spike as f32 * 0.64 - 2.6;
                geo.tube(
                    [3.59, -0.27, along],
                    [4.32, 0.88 - 0.3 * (spike % 3) as f32, along + 0.28],
                    0.27,
                    0.,
                    4,
                    [FIRE, GOLD][spike % 2],
                );
            }
            continue;
        }
        geo.box3([sign * 3.68, 0.06, 0.], [0.22, 0.62, 5.89], RUST);
        strip(
            &mut geo,
            vec3(3.68 * sign, 0.38, 0.),
            Vec3::X * 0.13,
            Vec3::NEG_Z * 5.68,
            lamp,
        );
        strip(
            &mut geo,
            vec3(0., -0.42, sign * 2.97),
            Vec3::X * 7.44 * sign,
            Vec3::Y * 0.32,
            beam,
        );
        let post = 3.77 * sign;
        geo.box3([post, 0.72, -2.54], [0.41, 1.83, 0.5], NAVY);
        geo.block(
            [post, 1.52, -2.54],
            [0.83, 0.83, 0.54],
            [0., 0., PI * 0.25],
            RUST,
        );
        geo.block(
            [post, 1.52, -2.54],
            [0.62, 0.62, 0.57],
            [0., 0., PI * 0.25],
            lamp,
        );
        strip(
            &mut geo,
            vec3(post, 1.52, -2.24),
            Vec3::X * 0.32,
            Vec3::Y * 0.32,
            PAPER,
        );
        if arch {
            geo.block(
                [4.26 * sign, 0.98, 0.],
                [0.44, 0.36, 6.64],
                [0.47, 0., 0.],
                RUST,
            );
            geo.box3([4.23 * sign, 1.75, -2.57], [0.59, 5.82, 0.56], RUST);
            geo.block(
                [3.42 * sign, 5.33, -2.57],
                [0.59, 2.39, 0.56],
                [0., 0., sign * 0.79],
                beam,
            );
            strip(
                &mut geo,
                vec3(4.23 * sign, 3.21, -2.27),
                Vec3::X * 0.28,
                Vec3::Y * 2.02,
                lamp,
            );
        }
    }
    if arch {
        geo.box3([0., 6.07, -2.57], [5.57, 0.58, 0.6], RUST);
        strip(
            &mut geo,
            vec3(0., 6.07, -2.25),
            Vec3::X * 5.41,
            Vec3::Y * 0.31,
            lamp,
        );
        geo.box3([0., 5.8, -2.53], [1.8, 1.05, 0.72], NAVY);
        chevron(
            &mut geo,
            vec3(0., 5.54, -2.15),
            Vec3::X * 0.69,
            Vec3::NEG_Y,
            lamp,
        );
    }
    strip(
        &mut geo,
        vec3(0., 0.028, -2.69),
        Vec3::X * 6.39,
        Vec3::NEG_Z * 0.46,
        beam,
    );
    for step in -6..=6 {
        strip(
            &mut geo,
            vec3(step as f32 * 0.47, 0.038, -2.69),
            Vec3::X * 0.23,
            vec3(0.24, 0., -0.46),
            NAVY,
        );
    }
    geo
}

fn blaze() -> Geo {
    let mut geo = Geo::new();
    for (center, size, color) in [
        ([0.27, 1.86, -0.51], 0.7, 0x452946),
        ([0.72, 1.67, -0.27], 0.51, 0x953644),
        ([0.1, 0.57, 0.], 1.06, 0xae2022),
        ([-0.46, 1.29, -0.22], 0.74, 0xe73e18),
        ([0.38, 1.14, 0.19], 0.74, FIRE),
        ([-0.18, 0.52, 0.42], 0.99, 0xff7015),
        ([0., 0.4, 0.72], 0.78, GOLD),
        ([-0.23, 0.44, 0.99], 0.52, PAPER),
    ] {
        geo.ell(center, [size; 3], 5, 3, color);
    }
    for step in 0..12 {
        let angle = step as f32 * 2.4;
        let (sine, cosine) = angle.sin_cos();
        let direction = vec3(sine, 0.18 + (step % 4) as f32 * 0.53, cosine);
        let tint = [GOLD, FIRE, 0xffee7a, BRASS][step % 4];
        geo.tube(
            (direction * 0.61).into(),
            (direction * 1.85).into(),
            0.19,
            0.,
            3,
            tint,
        );
        let shard = direction * 2.13;
        geo.tri(
            shard.into(),
            (shard + Vec3::Y * 0.26).into(),
            (shard + vec3(0.21, 0., sine * 0.31)).into(),
            if step % 3 == 0 { IRON } else { tint },
        );
    }
    for sign in SIDES {
        geo.block(
            [sign * 1.19, 2.14, -0.25],
            [0.29, 0.75, 0.28],
            [0.64, 0., -0.69 * sign],
            RUST,
        );
        geo.block(
            [sign * 1.28, 2.27, -0.18],
            [0.32, 0.14, 0.32],
            [0.64, 0., -0.69 * sign],
            GOLD,
        );
    }
    geo
}

fn torrent() -> Geo {
    let mut geo = Geo::new();
    strip(
        &mut geo,
        vec3(0., 0., 16.),
        Vec3::X * 15.,
        Vec3::NEG_Z * 68.,
        0x096889,
    );
    for sign in SIDES {
        for index in 0..7 {
            let along = index as f32 * 8. - 6.;
            let pier = sign * 6.45;
            geo.box3([pier, 0.3, along], [0.84, 2.6, 1.14], IRON);
            strip(
                &mut geo,
                vec3(pier, 0.74, along + 0.58),
                Vec3::X * 0.85,
                Vec3::Y * 0.27,
                BRASS,
            );
            strip(
                &mut geo,
                vec3(pier - sign * 0.43, 0.74, along),
                Vec3::Z * 1.14,
                Vec3::Y * 0.27,
                BRASS,
            );
            geo.box3([pier, 1.51, along], [0.97, 0.25, 1.28], 0x70c9bd);
            chevron(
                &mut geo,
                vec3(pier, 0.06, along - 1.),
                Vec3::X * 1.21,
                Vec3::NEG_Z * 4.,
                MINT,
            );
        }
    }
    for index in 0..166 {
        let across = (index * 41 % 101) as f32 * 0.14 - 7.;
        let along = (index * 67 % 163) as f32 * 0.36 - 13.;
        let tint = [0x159eac, 0x0b839c, 0x35d5cc, 0xa6ffe3][index % 4];
        geo.tri(
            [across, 0.02, along - 2.1],
            [across, 0.013, along + 2.8],
            [across + 0.26, 0.055, along],
            tint,
        );
    }
    geo
}

fn depths() -> Geo {
    let mut geo = Geo::new();
    for (level, color) in [(-0.32, 0x08829e), (-4.4, 0x073c59)] {
        strip(
            &mut geo,
            vec3(0., level, 17.),
            Vec3::X * 16.,
            Vec3::NEG_Z * 74.,
            color,
        );
    }
    for sign in SIDES {
        strip(
            &mut geo,
            vec3(0., -2.3, 17. + 36. * sign),
            Vec3::X * 16.,
            Vec3::Y * 5.,
            0x085778,
        );
        strip(
            &mut geo,
            vec3(7.3 * sign, -2.3, 17.),
            Vec3::Z * 74.,
            Vec3::Y * 5.,
            0x075377,
        );
        for step in 0..12 {
            let along = step as f32 * 5. - 12.;
            let head = -1.3 - (step % 3) as f32 * 0.6;
            geo.tube(
                [sign * 7., -4.5, along],
                [sign * 7.3, head, along + 0.4],
                2.3,
                1.1,
                5,
                0x154763,
            );
            for plant in 0..4 {
                let root = vec3(sign * 5.9, -3.5, along + 0.45 * plant as f32);
                let tip = root + vec3(-sign * plant as f32 * 0.23, 2.4 - plant as f32 * 0.36, 0.76);
                geo.tri(
                    root.into(),
                    (root + Vec3::X * 0.35).into(),
                    tip.into(),
                    [0x0fafa0, 0x137a83][plant % 2],
                );
            }
        }
    }
    for step in 0..95 {
        let across = (step * 37 % 83) as f32 * 0.16 - 6.7;
        let along = (step * 31 % 89) as f32 * 0.69 - 13.;
        let color = [0x29c6c4, 0x16a9c0, 0x066384][step % 3];
        geo.tri(
            [across, -0.34, along],
            [across + 1.66, -0.36, along + 0.35],
            [across + 0.7, -0.4, along + 0.54],
            color,
        );
        strip(
            &mut geo,
            vec3(across, -4.38, along),
            vec3(1.48, 0., 0.54),
            Vec3::NEG_Z * 0.12,
            0x07939c,
        );
    }
    for index in 0..32 {
        let across = 1.2 + (index * 13 % 18) as f32 * 0.28;
        let along = (index * 19 % 35) as f32 - 12.;
        let color = [0x7cfaef, 0x078bab, 0x22b6bc][index % 3];
        strip(
            &mut geo,
            vec3(across, -0.36, along),
            vec3(1.3, 0., -0.38),
            Vec3::Z * 0.09,
            color,
        );
        strip(
            &mut geo,
            vec3(across, -4.31, along),
            vec3(1.83, 0., 0.63),
            Vec3::Z * 0.13,
            0x11778c,
        );
    }
    geo
}

fn shoal() -> Geo {
    let mut geo = Geo::new();
    for school in 0..4 {
        for index in 0..7 {
            let across = (index * 5 % 7) as f32 * 0.61 - 1.3;
            let height = -1.42 - (index * 3 % 5) as f32 * 0.32;
            let along = school as f32 * 8.8 - 8. + (index * 4 % 7) as f32 * 0.54;
            let center = vec3(across, height, along);
            let tail = center + Vec3::X * 0.29;
            let color = [0xffb23c, MINT, 0x28b8d8][index % 3];
            geo.ell(center.into(), [0.32, 0.135, 0.09], 4, 2, color);
            geo.tri(
                tail.into(),
                (tail + vec3(0.16, 0.13, 0.)).into(),
                (tail + vec3(0.16, -0.14, 0.)).into(),
                color,
            );
            geo.tri(
                (center + Vec3::Y * 0.09).into(),
                (center + vec3(0.16, 0.21, 0.)).into(),
                (center + Vec3::X * 0.21).into(),
                PAPER,
            );
        }
    }
    geo
}

fn wharf() -> Geo {
    let mut geo = Geo::new();
    geo.box3([-4.85, -1.36, -6.], [6.38, 4.76, 12.], IRON);
    for offset in [0.59, -1.36] {
        strip(
            &mut geo,
            vec3(-4.85, offset, 0.03),
            Vec3::X * 6.36,
            Vec3::Y * 0.83,
            NAVY,
        );
        for index in 0..9 {
            let end = vec3(-1.94 - index as f32 * 0.69, offset, 0.055);
            chevron(&mut geo, end, Vec3::Y * 0.31, Vec3::X * 0.77, MINT);
        }
        for index in 0..6 {
            let end = vec3(-1.64, offset, -0.75 - index as f32 * 1.2);
            chevron(&mut geo, end, Vec3::Y * 0.3, Vec3::NEG_Z * 0.84, MINT);
        }
    }
    for along in [1.55, 4.75, 8., 11.25, 14.5, 17.75, 21.] {
        for height in [0.055, -3.05] {
            chevron(
                &mut geo,
                vec3(0., height, along),
                Vec3::X * 0.97,
                Vec3::NEG_Z * 1.3,
                MINT,
            );
        }
    }
    for across in [-1.47, 2.75] {
        geo.tube(
            [across, -3.9, BOOM],
            [across, 1.07, BOOM],
            0.22,
            0.14,
            6,
            RUST,
        );
        geo.ell([across, 1.11, BOOM], [0.26; 3], 6, 2, FIRE);
    }
    geo.box3([0.65, 0.36, BOOM], [4.26, 0.45, 0.41], FIRE);
    for index in 0..8 {
        let across = -1.2 + index as f32 * 0.51;
        strip(
            &mut geo,
            vec3(across, 0.36, BOOM + 0.21),
            Vec3::X * 0.2,
            vec3(0.25, 0.45, 0.),
            GOLD,
        );
        geo.tube(
            [across, 0.16, BOOM],
            [across, -0.73, BOOM],
            0.2,
            0.,
            4,
            FIRE,
        );
    }
    geo.box3([0., -0.56, LIFT - 3.54], [2.58, 4.3, 0.28], NAVY);
    for height in [0.34, 0.91, 1.45, -0.93, -1.47, -2.01] {
        chevron(
            &mut geo,
            vec3(0., height, LIFT - 3.38),
            Vec3::X * 0.72,
            Vec3::Y * 0.86,
            MINT,
        );
    }
    for sign in SIDES {
        let across = sign * 1.52;
        geo.box3([across, -0.45, LIFT - 1.39], [0.28, 5.81, 0.42], BRASS);
        geo.box3([across, -0.45, LIFT - 1.15], [0.11, 5.8, 0.07], MINT);
        geo.box3([across, 1.56, LIFT - 2.49], [0.25, 0.24, 2.26], RUST);
        geo.box3([across, 0.12, LIFT - 3.54], [0.25, 2.88, 0.28], RUST);
    }
    geo
}

fn lift() -> Geo {
    let mut geo = Geo::new();
    geo.box3([0., -0.28, 0.], [3.3, 0.56, 2.72], BRASS);
    geo.box3([0., -0.26, 0.], [3.34, 0.31, 2.76], IRON);
    strip(
        &mut geo,
        vec3(0., 0.01, 0.),
        Vec3::X * 2.83,
        Vec3::NEG_Z * 2.43,
        0x085361,
    );
    for index in 0..3 {
        chevron(
            &mut geo,
            vec3(-0.89 + 0.69 * index as f32, 0.03, 0.),
            Vec3::Z * 0.8,
            Vec3::NEG_X,
            MINT,
        );
    }
    geo.box3([1.55, 0.35, 0.], [0.17, 0.78, 2.69], BRASS);
    geo.box3([1.55, 0.78, 0.], [0.2, 0.09, 2.68], MINT);
    geo
}

impl Art {
    pub(super) unsafe fn new(_stage: usize) -> Self {
        Self {
            bays: std::array::from_fn(|index| {
                Mesh::new(bay(index & 1 != 0, index & 2 != 0, index & 4 != 0))
            }),
            blaze: Mesh::new(blaze()),
            torrent: Mesh::new(torrent()),
            depths: Mesh::new(depths()),
            shoal: Mesh::new(shoal()),
            wharf: Mesh::new(wharf()),
            lift: Mesh::new(lift()),
        }
    }

    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        _motion: &Motion,
    ) {
        let Some(floor) = game
            .platforms
            .iter()
            .find(|floor| floor.index >= game.deck && span(floor.index).is_some())
        else {
            return;
        };
        let bridge = span(floor.index).unwrap();
        let active = floor.index == game.deck;
        let elapsed = game.bridge.elapsed.unwrap_or(-5.);
        let below = game.player.pos.y < -0.3;
        let deep = game.player.eye().y < WATER;
        let mut panels = 0;
        for panel in 0..PANELS {
            let start = bridge.start(panel);
            let depth = bridge.start(panel + 1) - start;
            let center = floor.center + Vec3::Z * (floor.depth * 0.5 - start - depth * 0.5);
            let age = elapsed - bridge.breaks(panel);
            if deep
                || age > 0.87
                || !view.visible(center, 7.5)
                || below && (center.z - game.player.pos.z).abs() < depth * 0.5 + 3.8
            {
                continue;
            }
            let side = if panel % 2 == 0 {
                bridge.flank
            } else {
                -bridge.flank
            };
            let tremor = ((age + 0.74) / 0.74).clamp(0., 1.);
            let fall = age.max(0.);
            let shift = vec3(
                side * (fall * 2.43 + tremor * (age * 57.).sin() * 0.068),
                tremor * (age * 84.).sin() * 0.048 - 12.8 * fall * fall,
                0.,
            );
            let pose =
                Quat::from_rotation_z(side * (fall * 1.54 + 0.032 * tremor * (age * 48.).sin()))
                    * Quat::from_rotation_x(-fall * 1.24);
            let arch = matches!(panel, 0 | 3 | 6);
            let alarm = age > -1.6 && (age >= -0.26 || (age * 21.).sin() > 0.);
            let broken = (2..=5).contains(&panel) && elapsed > bridge.breaks(panel - 2) + 0.08;
            let index = usize::from(arch) + 2 * usize::from(alarm) + 4 * usize::from(broken);
            let matrix = Mat4::from_scale_rotation_translation(
                vec3(if broken { -side } else { 1. }, 1., depth / 6.),
                pose,
                center + shift,
            );
            light.draw(
                &self.bays[index],
                view.clip * matrix,
                0.,
                (0.12 - age.abs()).max(0.) * 3.1,
                Layer::Scene,
            );
            panels += 1;
        }
        if !active {
            return;
        }
        let mut bursts = if deep {
            0
        } else if panels > 5 {
            2
        } else {
            3
        };
        for panel in (0..PANELS).rev() {
            let age = elapsed - bridge.breaks(panel);
            if !(0.0..1.18).contains(&age) {
                continue;
            }
            let side = if panel % 2 == 0 {
                bridge.flank
            } else {
                -bridge.flank
            };
            let back = floor.center + Vec3::Z * (floor.depth * 0.5);
            if age < 0.84 && bursts > 0 {
                let center = back - Vec3::Z * (bridge.start(panel) + bridge.start(panel + 1)) * 0.5;
                let origin = center + vec3(side * 1.75, 0.33 + age * 2.3, 0.);
                if view.visible(origin, 3.1) && origin.distance_squared(game.player.eye()) > 10. {
                    let scale = (age * 7. + 0.33).min(1.86) * (1. - age / 0.84).sqrt();
                    light.draw(
                        &self.blaze,
                        view.clip * transform(origin, side * age, scale),
                        side * age,
                        0.,
                        Layer::Scene,
                    );
                    bursts -= 1;
                }
            }
            if panel <= 4 && bursts > 0 {
                let along = bridge.start(panel + 3) + if panel == 4 { 1.5 } else { -0.55 };
                let origin =
                    back + vec3(-side * (3.67 + age * 0.56), 0.38 + 1.95 * age * age, -along);
                if view.visible(origin, 3.5) && origin.distance_squared(game.player.eye()) > 10. {
                    let peak = if panel == 4 { 1.08 } else { 1.72 };
                    let size = (age * 10. + 0.32).min(peak) * (1. - age / 1.18).sqrt();
                    let angle = side * (0.78 - age * 1.23);
                    let plume = Mat4::from_scale_rotation_translation(
                        vec3(1., 1.18 + age * 0.52, 1.) * size,
                        Quat::from_rotation_z(side * age * 0.31) * Quat::from_rotation_y(angle),
                        origin,
                    );
                    light.draw(
                        &self.blaze,
                        view.clip * plume,
                        angle,
                        (0.1 - age).max(0.) * 4.,
                        Layer::Scene,
                    );
                    bursts -= 1;
                }
            }
        }
        let channel = bridge.channel(game.platforms[2]);
        let river = if deep { &self.depths } else { &self.torrent };
        let mirror = Mat4::from_scale(vec3(bridge.flank, 1., 1.));
        let root = Mat4::from_translation(channel.with_x(0.)) * mirror;
        light.draw(river, view.clip * root, 0., 0., Layer::Scene);
        if view.visible(channel - Vec3::Z * 5., 9.) || game.bridge.swimming {
            let local = view.clip * Mat4::from_translation(channel) * mirror;
            if deep {
                let drift = vec3(
                    (game.time * 1.6).sin() * 0.87,
                    (game.time * 2.4).sin() * 0.21,
                    0.,
                );
                light.draw(
                    &self.shoal,
                    local * Mat4::from_translation(drift),
                    0.,
                    0.,
                    Layer::Scene,
                );
            }
            light.draw(&self.wharf, local, 0., 0., Layer::Scene);
            let offset = vec3(0., game.bridge.lift_height() - WATER, LIFT);
            light.draw(
                &self.lift,
                local * Mat4::from_translation(offset),
                0.,
                0.,
                Layer::Scene,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loaded_meshes_fit_the_viaduct_budget() {
        let span = 3 * bay(true, true, false).count() + 4 * bay(false, true, true).count();
        let dock = wharf().count() + lift().count();
        let dry = span + 2 * blaze().count() + torrent().count() + dock;
        let submerged = depths().count() + shoal().count() + dock;
        assert!(
            dry <= 3800 && submerged <= 3800,
            "dry {dry}, submerged {submerged}"
        );
    }
}
