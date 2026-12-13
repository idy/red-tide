use super::*;
use crate::game::{locks, Platform};

const STEEL: u32 = 0x304768;
const COBALT: u32 = 0x192e50;
const DARK: u32 = 0x0b132b;
const ELECTRIC: u32 = 0x43efff;
const PINK: u32 = 0xff50c2;
const VIOLET: u32 = 0x362560;
const SIDES: [f32; 2] = [-1., 1.];

fn panel(geo: &mut Geo, center: Vec3, across: Vec3, up: Vec3, color: u32) {
    let half = across * 0.5;
    let rise = up * 0.5;
    geo.quad(
        (center - half - rise).into(),
        (center + half - rise).into(),
        (center + half + rise).into(),
        (center - half + rise).into(),
        color,
    );
}

fn band(geo: &mut Geo, center: Vec3, axis: Vec3, radii: [f32; 2], facets: usize, color: u32) {
    let radial = |index: usize| {
        let (sine, cosine) = (TAU * (index % facets) as f32 / facets as f32).sin_cos();
        Vec3::X * cosine + axis * sine
    };
    for index in 0..facets {
        let start = radial(index);
        let end = radial(index + 1);
        geo.quad(
            (center + start * radii[0]).into(),
            (center + start * radii[1]).into(),
            (center + end * radii[1]).into(),
            (center + end * radii[0]).into(),
            color,
        );
    }
}

fn beacon() -> Geo {
    let mut geo = Geo::new();
    geo.tube([0., 0., -0.27], [0., 0., 0.09], 0.9, 0.73, 8, 0xe33913);
    geo.tube([0., 0., 0.1], [0., 0., 0.33], 0.63, 0.43, 8, GOLD);
    geo.ell([0., 0., 0.34], [0.37, 0.37, 0.22], 6, 2, PAPER);
    band(&mut geo, Vec3::Z * 0.03, Vec3::Y, [0.8, 0.96], 8, GOLD);
    for index in 0..4 {
        let angle = index as f32 * PI * 0.5;
        let (sine, cosine) = angle.sin_cos();
        let axis = vec3(cosine, sine, 0.);
        let wing = vec3(-sine, cosine, 0.) * 0.235;
        let tip = axis * 1.03 + Vec3::Z * 0.12;
        let tail = tip + axis * 0.35;
        geo.tri(
            tip.into(),
            (tail - wing).into(),
            (tail + wing).into(),
            PAPER,
        );
    }
    geo
}

fn tunnel() -> Geo {
    let mut geo = Geo::new();
    panel(
        &mut geo,
        vec3(0., 7.2, 0.),
        Vec3::X * 8.,
        Vec3::Z * 26.,
        DARK,
    );
    for sign in SIDES {
        let neon = if sign < 0. { ELECTRIC } else { 0xff579c };
        let at = |across, level, depth| vec3(sign * across, level, depth);
        panel(
            &mut geo,
            at(6.1, 2., 0.),
            Vec3::Z * sign * 26.,
            Vec3::Y * 7.,
            COBALT,
        );
        panel(
            &mut geo,
            at(5.05, 6.25, 0.),
            Vec3::Z * sign * 26.,
            vec3(-sign * 2.1, 1.9, 0.),
            STEEL,
        );
        for (across, level, radius, paint) in [
            (1.55, 6.85, 0.32, 0x397492),
            (4.15, 5.75, 0.46, 0xbf4d35),
            (5.65, 1.15, 0.37, 0x226686),
        ] {
            geo.tube(
                at(across, level, -13.).into(),
                at(across, level, 13.).into(),
                radius,
                radius,
                6,
                paint,
            );
        }
        for (across, level, width, color) in [
            (0.2, 7.12, 0.14, ELECTRIC),
            (3.13, 6.92, 0.24, neon),
            (3.84, 0.03, 0.09, ELECTRIC),
        ] {
            panel(
                &mut geo,
                at(across, level, 0.),
                Vec3::X * width,
                Vec3::NEG_Z * 26.,
                color,
            );
        }
        for step in 0..6 {
            let depth = 12.7 - step as f32 * 5.08;
            geo.box3(at(5.52, 1.9, depth).into(), [1.16, 6.2, 0.52], DARK);
            geo.block(
                at(4.32, 5.44, depth).into(),
                [1.04, 3.8, 0.54],
                [0., 0., sign * 0.85],
                COBALT,
            );
            geo.box3(at(1.66, 6.64, depth).into(), [3.34, 0.68, 0.54], COBALT);
            for (position, along, color) in [
                (at(5.18, 2.16, depth + 0.27), Vec3::Y * 3.5, neon),
                (
                    at(4.31, 5.48, depth + 0.29),
                    vec3(-sign * 1.91, 1.7, 0.),
                    ELECTRIC,
                ),
                (at(5.46, 0.94, depth + 0.27), Vec3::Y * 1.42, PAPER),
            ] {
                panel(&mut geo, position, Vec3::X * 0.18, along, color);
            }
            if step == 5 {
                continue;
            }
            let middle = depth - 2.54;
            panel(
                &mut geo,
                at(5.98, 3.19, middle),
                Vec3::Z * sign * 4.5,
                Vec3::Y * 3.74,
                DARK,
            );
            for level in [2., 4.55] {
                panel(
                    &mut geo,
                    at(5.88, level, middle),
                    Vec3::Z * sign * 3.93,
                    Vec3::Y * 0.12,
                    neon,
                );
            }
            for index in 0..4 {
                let pos = at(5.84, 3.2, middle + index as f32 * 0.86 - 1.3);
                panel(
                    &mut geo,
                    pos,
                    Vec3::Z * sign * 0.38,
                    vec3(0., 2., 0.84),
                    STEEL,
                );
            }
            panel(
                &mut geo,
                at(4.47, -0.07, middle),
                Vec3::X * 1.56,
                Vec3::NEG_Z * 4.95,
                0x128eab,
            );
            for foam in 0..9 {
                let across = 3.7 + (foam * 13 % 9) as f32 * 0.15;
                let center = at(across, -0.048, middle + (foam * 7 % 9) as f32 * 0.48 - 2.12);
                geo.tri(
                    center.into(),
                    (center + vec3(0.18, 0., 0.14)).into(),
                    (center + vec3(0.03, 0., -0.72)).into(),
                    [ELECTRIC, 0x31c2cd, 0x076992][foam % 3],
                );
            }
        }
        for depth in [-9.65, 0.52, 10.67] {
            let outfall = at(4.74, 1.46, depth);
            geo.tube(
                at(6., 1.46, depth).into(),
                outfall.into(),
                0.68,
                0.66,
                8,
                0xe96b34,
            );
            geo.tube(
                outfall.into(),
                (outfall - Vec3::X * sign * 0.2).into(),
                0.77,
                0.77,
                8,
                STEEL,
            );
            for stream in 0..4 {
                let width = 0.26;
                let offset = stream as f32 * width - 0.39;
                let start = outfall + vec3(-sign * 0.25, 0.1, offset);
                let end = start + vec3(-sign * 0.48, -1.59, 0.);
                panel(
                    &mut geo,
                    (start + end) * 0.5,
                    Vec3::Z * sign * width,
                    start - end,
                    [0x18aabc, ELECTRIC, 0x6fe9f2, 0x13b6d3][stream],
                );
                geo.ell(
                    end.into(),
                    [0.39, 0.14 + 0.08 * (stream % 2) as f32, 0.36],
                    4,
                    2,
                    0x97fff4,
                );
            }
        }
    }
    geo
}

fn gate() -> Geo {
    let mut geo = Geo::new();
    geo.box3([0., 3.2, -0.4], [10., 6.4, 0.78], DARK);
    for index in 0..7 {
        let level = index as f32 * 0.82 + 0.72;
        let paint = if index % 2 == 0 { STEEL } else { 0x273957 };
        panel(
            &mut geo,
            vec3(0., level, 0.02),
            Vec3::X * 9.96,
            Vec3::Y * 0.75,
            paint,
        );
        panel(
            &mut geo,
            vec3(0., level - 0.37, 0.045),
            Vec3::X * 8.8,
            Vec3::Y * 0.05,
            0xf24652,
        );
    }
    for sign in SIDES {
        geo.box3([4.06 * sign, 3.2, 0.12], [0.84, 6.4, 0.35], COBALT);
        geo.box3([3.86 * sign, 3.2, 0.31], [0.17, 5.5, 0.06], 0xff4243);
        for level in [0.21, 6.1] {
            for index in 0..7 {
                let center = vec3(sign * (0.27 + index as f32 * 0.56), level, 0.14);
                panel(
                    &mut geo,
                    center,
                    Vec3::X * 0.31,
                    vec3(sign * 0.27, 0.4, 0.),
                    0xe96727,
                );
            }
        }
        geo.block(
            [2.53 * sign, 3.04, 0.12],
            [2.34, 4.8, 0.22],
            [0., 0., sign * 0.1],
            DARK,
        );
    }
    geo.tube([0., 2.41, 0.], [0., 2.41, 0.38], 1.22, 1., 8, DARK);
    band(
        &mut geo,
        vec3(0., 2.41, 0.39),
        Vec3::Y,
        [0.84, 0.95],
        8,
        ELECTRIC,
    );
    geo.tri(
        [-0.49, 2.34, 0.4],
        [0.09, 2.34, 0.4],
        [0.37, 3.16, 0.4],
        ELECTRIC,
    );
    geo.tri(
        [0.49, 2.5, 0.4],
        [-0.32, 1.68, 0.4],
        [-0.09, 2.5, 0.4],
        ELECTRIC,
    );
    geo
}

fn sweep(high: bool) -> Geo {
    let mut geo = Geo::new();
    let direction = if high { -1. } else { 1. };
    let paint = if high { 0xb73afb } else { 0xff2534 };
    let edge = if high { 0xff8ef3 } else { 0xff9138 };
    geo.box3([0.; 3], [7.46, 0.47, 0.41], paint);
    geo.box3([0., 0., 0.213], [7.4, 0.097, 0.034], edge);
    for sign in SIDES {
        geo.box3([3.62 * sign, 0., 0.], [0.4, 0.68, 0.71], DARK);
        geo.box3([3.57 * sign, 0., 0.], [0.21, 0.72, 0.78], edge);
    }
    for index in -2..=2 {
        let center = vec3(index as f32 * 1.32, 0., 0.26);
        for sign in SIDES {
            let across = vec3(sign * 0.36, -direction * 0.25, 0.);
            panel(
                &mut geo,
                center + across * 0.5 + Vec3::Y * direction * 0.12,
                across,
                Vec3::Y * 0.17,
                PAPER,
            );
        }
    }
    geo
}

fn silo() -> Geo {
    let mut geo = Geo::new();
    let point = |index: usize| {
        let (sine, cosine) = (TAU * index as f32 / 20.).sin_cos();
        vec3(cosine, 0., sine)
    };
    for index in 0..20 {
        let start = point(index);
        let end = point(index + 1);
        let radial = (start + end) * 0.5;
        let cross = end - start;
        let glow = if radial.x < 0. { PINK } else { ELECTRIC };
        for (level, width, color) in [
            (-8.5, 1.8, VIOLET),
            (-7.46, 0.22, glow),
            (11.4, 1.45, VIOLET),
            (10.6, 0.16, glow),
            (15.4, 0.52, glow),
        ] {
            panel(
                &mut geo,
                radial * 12.3 + Vec3::Y * level,
                cross * 12.3,
                Vec3::Y * width,
                color,
            );
        }
        if radial.x.abs() < 0.53 {
            continue;
        }
        let center = radial * 12.4 + Vec3::Y * 2.8;
        panel(&mut geo, center, cross * 12.45, Vec3::Y * 34., 0x211840);
        panel(
            &mut geo,
            center - radial * 0.1,
            cross * 10.6,
            Vec3::Y * 33.,
            0x493671,
        );
        panel(
            &mut geo,
            center - radial * 0.2,
            cross * 6.6,
            Vec3::Y * 32.,
            DARK,
        );
        panel(
            &mut geo,
            center - radial * 0.3,
            cross * 2.1,
            Vec3::Y * 31.,
            glow,
        );
        for tick in -4..=4 {
            let stripe = center - radial * 0.42 + Vec3::Y * (tick as f32 * 2.45);
            panel(&mut geo, stripe, cross * 8., Vec3::Y * 0.3, VIOLET);
        }
    }
    for sign in SIDES {
        let glow = if sign < 0. { PINK } else { ELECTRIC };
        for depth in [-8.25, 0., 8.25] {
            let across = if depth == 0. { 9.3 } else { 6.84 };
            let mid = vec3(sign * across, 2., depth);
            geo.box3(mid.into(), [1.37, 25., 1.46], VIOLET);
            geo.box3((mid + Vec3::Z * 0.77).into(), [0.32, 23., 0.16], glow);
            geo.box3(
                (mid - Vec3::X * sign * 0.72).into(),
                [0.12, 23., 0.45],
                glow,
            );
            for level in [-4.3, 1.68, 7.14] {
                let shelf = mid.with_y(level);
                geo.box3(shelf.into(), [1.73, 1.01, 1.77], 0x9a8aca);
                geo.box3((shelf + Vec3::Y * 0.08).into(), [1.86, 0.53, 1.91], VIOLET);
                panel(
                    &mut geo,
                    shelf + Vec3::Z * 0.98,
                    Vec3::X * 1.2,
                    Vec3::Y * 0.118,
                    glow,
                );
            }
        }
    }
    geo
}

fn suspensions() -> Geo {
    let mut geo = Geo::new();
    for sign in SIDES {
        let glow = if sign < 0. { PINK } else { ELECTRIC };
        let truss = vec3(sign * 4.9, 7.86, -11.77);
        geo.block(
            truss.into(),
            [0.71, 6.65, 0.77],
            [0., 0., -0.66 * sign],
            0x8175af,
        );
        panel(
            &mut geo,
            truss + Vec3::Z * 0.4,
            Vec3::X * 0.21,
            vec3(sign * 3.94, 5.1, 0.),
            glow,
        );
        let axle = vec3(sign * 3., 5.5, -11.42);
        geo.tube(
            (axle - Vec3::Z * 0.81).into(),
            (axle + Vec3::Z * 0.25).into(),
            1.65,
            1.61,
            8,
            VIOLET,
        );
        band(
            &mut geo,
            axle + Vec3::Z * 0.29,
            Vec3::Y,
            [1.34, 1.61],
            8,
            glow,
        );
    }
    geo
}

fn orbit() -> Geo {
    let mut geo = Geo::new();
    for index in 0..12 {
        let angle = index as f32 * TAU / 12.;
        let (sine, cosine) = angle.sin_cos();
        let center = vec3(sine * 10.65, 0., cosine * 10.65);
        let shade = if index % 2 == 0 { 0xff94e6 } else { ELECTRIC };
        geo.block(center.into(), [4.85, 0.98, 1.86], [0., angle, 0.12], VIOLET);
        geo.block(center.into(), [4.4, 0.24, 1.94], [0., angle, 0.12], shade);
    }
    geo
}

fn lift(slot: usize) -> Geo {
    let mut geo = Geo::new();
    let neon = if slot == 0 { PINK } else { ELECTRIC };
    let trim = if slot == 0 { 0xc43e9b } else { 0x268cd4 };
    geo.box3([0., -0.58, 0.], [5.95, 1.13, 16.98], 0x211b47);
    geo.box3([0., -0.32, 0.], [5.99, 0.17, 17.], trim);
    geo.box3([0., -1.32, 0.], [5.42, 0.51, 16.03], 0x594a87);
    for sign in SIDES {
        geo.box3([sign * 2.71, -0.21, 0.], [0.46, 0.42, 16.96], 0x7566a2);
        panel(
            &mut geo,
            vec3(sign * 2.71, 0.01, 0.),
            Vec3::X * 0.18,
            Vec3::NEG_Z * 16.95,
            neon,
        );
        panel(
            &mut geo,
            vec3(sign * 2.3, 0., 0.),
            Vec3::X * 0.09,
            Vec3::NEG_Z * 16.94,
            trim,
        );
    }
    for index in -4..=4 {
        let center = Vec3::Z * (index as f32 * 1.88);
        panel(
            &mut geo,
            center,
            Vec3::X * 4.34,
            Vec3::NEG_Z * 1.78,
            0x493f70,
        );
        for sign in SIDES {
            let stripe = center + vec3(sign * 1.94, 0.025, 0.);
            panel(
                &mut geo,
                stripe,
                vec3(0.17, 0., 0.),
                Vec3::NEG_Z * 0.86,
                neon,
            );
        }
    }
    geo
}

fn magnet(slot: usize) -> Geo {
    let mut geo = Geo::new();
    let color = if slot == 0 { PINK } else { ELECTRIC };
    let shape = if slot == 0 { 4 } else { 8 };
    geo.tube([0., 0.03, 0.], [0., 0.1, 0.], 1.79, 1.72, 8, DARK);
    for (radius, width, paint) in [(1.64, 0.21, color), (1.26, 0.06, PAPER), (1., 0.85, color)] {
        band(
            &mut geo,
            Vec3::Y * 0.11,
            Vec3::NEG_Z,
            [radius - width, radius],
            8,
            paint,
        );
    }
    let emblem = vec3(0., 1.08, 0.);
    geo.tube(
        (emblem - Vec3::Z * 0.07).into(),
        emblem.into(),
        0.63,
        0.63,
        shape,
        DARK,
    );
    band(
        &mut geo,
        emblem + Vec3::Z * 0.03,
        Vec3::Y,
        [0.55, 0.7],
        shape,
        color,
    );
    geo.box3((emblem + Vec3::Z * 0.065).into(), [0.68, 0.13, 0.06], PAPER);
    if slot == 0 {
        geo.box3((emblem + Vec3::Z * 0.076).into(), [0.13, 0.68, 0.06], PAPER);
    }
    for sign in SIDES {
        let center = vec3(sign * 0.85, 0.7, 0.);
        panel(&mut geo, center, Vec3::X * 0.08, Vec3::Y * 0.9, color);
    }
    geo
}

fn shield(slot: usize) -> Geo {
    let mut geo = Geo::new();
    let color = if slot == 0 { PINK } else { ELECTRIC };
    geo.tube([0., 0., -0.19], [0., 0., 0.19], 1.38, 1.13, 8, 0x7a689b);
    geo.tube([0., 0., 0.2], [0., 0., 0.31], 0.98, 0.85, 8, DARK);
    for sign in SIDES {
        geo.block([sign * 0.82, 0., 0.3], [0.32, 1.55, 0.23], [0.; 3], VIOLET);
        geo.block(
            [0., 0., 0.415 + sign * 0.02],
            [0.23, 1.34, 0.16],
            [0., 0., sign * PI * 0.25],
            color,
        );
    }
    geo
}

enum Room {
    Pump {
        hall: Mesh,
        dam: Mesh,
        bars: [Mesh; 2],
    },
    Lab {
        shaft: Mesh,
        supports: Mesh,
        halo: Mesh,
        floors: [Mesh; 2],
        pads: [Mesh; 2],
        shields: [Mesh; 2],
    },
}

pub(super) struct Art {
    room: Room,
    core: Mesh,
}

impl Art {
    pub(super) unsafe fn new(stage: usize) -> Self {
        let room = if stage == 1 {
            Room::Pump {
                hall: Mesh::new(tunnel()),
                dam: Mesh::new(gate()),
                bars: [Mesh::new(sweep(false)), Mesh::new(sweep(true))],
            }
        } else {
            Room::Lab {
                shaft: Mesh::new(silo()),
                supports: Mesh::new(suspensions()),
                halo: Mesh::new(orbit()),
                floors: [0, 1].map(|slot| Mesh::new(lift(slot))),
                pads: [0, 1].map(|slot| Mesh::new(magnet(slot))),
                shields: [0, 1].map(|slot| Mesh::new(shield(slot))),
            }
        };
        Self {
            room,
            core: Mesh::new(beacon()),
        }
    }

    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        motion: &Motion,
    ) {
        let mut place = |mesh: &Mesh, pose: Mat4, flash: f32| {
            light.draw(mesh, view.clip * pose, 0., flash, Layer::Scene)
        };
        let shift = Mat4::from_translation;
        let current = game
            .platforms
            .iter()
            .filter(|floor| locks::chamber(floor.index) && floor.index >= game.deck)
            .min_by_key(|floor| floor.index);
        let Some(&floor) = current else { return };
        let active = floor.index == game.deck;
        if !active && (game.player.pos.z - floor.center.z > 44. || !view.visible(floor.center, 20.))
        {
            return;
        }
        let state = &game.locks;
        let time = motion.seconds;
        match &self.room {
            Room::Pump { hall, dam, bars } => {
                let shape = vec3(1., 1., floor.depth / 26.);
                place(hall, shift(floor.center) * Mat4::from_scale(shape), 0.);
                let open = if active { state.opened } else { 0. };
                let raised = open * open * (3. - 2. * open);
                let gate = floor.center.with_z(floor.front()) + Vec3::Y * 6.42 * raised;
                if view.visible(gate, 7.) {
                    place(dam, shift(gate), 0.);
                }
                if active {
                    for index in state.passed..locks::bars(game.deck) {
                        let bar = locks::bar(game, index);
                        if view.visible(bar.pos, 4.) {
                            place(
                                &bars[usize::from(bar.high)],
                                shift(bar.pos),
                                0.06 * (time * 7.).sin(),
                            );
                        }
                    }
                }
            }
            Room::Lab {
                shaft,
                supports,
                halo,
                floors,
                pads,
                shields,
            } => {
                let origin = if active { state.origin } else { floor.center };
                place(shaft, shift(origin), 0.);
                let raise = if active { state.opened * 6.2 } else { 0. };
                place(supports, shift(origin + Vec3::Y * raise), 0.);
                for sign in SIDES {
                    let center =
                        origin + Vec3::Y * (1.6 + sign * (8.35 + 0.76 * (time * 1.14).cos()));
                    let spin = Mat4::from_rotation_y(sign * time * 0.43);
                    place(halo, shift(center) * spin, 0.);
                }
                if active {
                    let base = Platform {
                        center: origin,
                        ..floor
                    };
                    for slot in 0..2 {
                        let rise = Vec3::Y * state.heights[slot];
                        let deck = origin + rise + Vec3::X * 3. * locks::flank(slot);
                        place(&floors[slot], shift(deck), 0.);
                        if state.health[slot] > 0 {
                            let pos = locks::pad(base, slot) + rise;
                            if view.visible(pos, 2.) {
                                let flash = 0.1 * (1. + (time * 4.1).cos());
                                let distance = (game.player.pos - pos).with_y(0.).length();
                                let height = ((distance - 1.24) * 0.52).clamp(0.06, 1.);
                                let pose = shift(pos + Vec3::Y * 0.034)
                                    * Mat4::from_scale(vec3(1., height, 1.));
                                place(&pads[slot], pose, flash);
                            }
                            let target = locks::terminal(base, slot);
                            if view.visible(target, 1.6)
                                && (state.riding != Some(slot) || state.window <= 0.)
                            {
                                place(&shields[slot], shift(target), 0.);
                            }
                        }
                    }
                }
            }
        }
        for node in game
            .drones
            .iter()
            .filter(|unit| matches!(unit.kind, locks::RELAY | locks::SWITCH))
        {
            if view.visible(node.pos, 1.7) {
                let urgent = node.kind == locks::SWITCH && state.window < 0.87;
                let speed = if urgent { 6.4 } else { 1.41 };
                let spin = Mat4::from_rotation_z(time * speed);
                let pulse = 1.0 + 0.07 * (time * speed * 3.2).sin();
                let pose = shift(node.pos) * spin * Mat4::from_scale(Vec3::splat(pulse));
                place(&self.core, pose, node.flash);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_room_meshes_fit_the_handheld_budget() {
        let pump =
            tunnel().count() + gate().count() + 3 * beacon().count() + 3 * sweep(true).count();
        let lab = silo().count()
            + suspensions().count()
            + 2 * orbit().count()
            + beacon().count()
            + (0..2)
                .map(|slot| lift(slot).count() + magnet(slot).count() + shield(slot).count())
                .sum::<usize>();
        println!("pump {pump}, lab {lab} triangles");
        assert!(pump <= 3800 && lab <= 3800);
    }
}
