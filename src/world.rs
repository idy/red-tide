use crate::mesh::Geo;
use glam::{vec3, Vec3};
use std::f32::consts::{PI, TAU};

const SIDES: [f32; 2] = [-1., 1.];
const DARK: u32 = 0x192339;
const STEEL: u32 = 0x526783;
const ICE: u32 = 0x8ffff7;
const GOLD: u32 = 0xffd675;

pub fn colors(stage: usize) -> [u32; 3] {
    match stage {
        0 => [0x147397, 0xffc584, 0x463552],
        1 => [0x1a2457, 0x51dbdc, 0x125580],
        2 => [0x070d2f, 0x6756aa, 0x191c48],
        3 => [0xb44138, 0xffb859, 0xad4c37],
        4 => [0x291449, 0xbb87e8, 0x412b75],
        5 => [0x320f2c, 0xf05b32, 0xff9621],
        6 => [0x1057a6, 0x84e2fa, 0xffe1b1],
        _ => [0x110d2d, 0xbc3862, 0x3d122f],
    }
}

fn blend(first: u32, second: u32, weight: f32) -> u32 {
    let mut result = 0;
    for shift in [0, 8, 16] {
        let channel = |rgb: u32| ((rgb >> shift) & 255u32) as f32;
        result |= ((channel(first) + (channel(second) - channel(first)) * weight) as u32) << shift;
    }
    result
}

fn quad(geo: &mut Geo, corners: [Vec3; 4], color: u32) {
    let [start, second, third, end] = corners.map(|point| point.to_array());
    geo.quad(start, second, third, end, color);
}

fn panel(geo: &mut Geo, center: Vec3, right: Vec3, up: Vec3, color: u32) {
    let (right, up) = (right * 0.5, up * 0.5);
    quad(
        geo,
        [
            center - right - up,
            center + right - up,
            center + right + up,
            center - right + up,
        ],
        color,
    );
}

fn ring(geo: &mut Geo, center: Vec3, right: Vec3, up: Vec3, inner: f32, sides: usize, color: u32) {
    let spoke = |step| {
        let (sine, cosine) = (TAU * (step % sides) as f32 / sides as f32).sin_cos();
        cosine * right + sine * up
    };
    for step in 0..sides {
        let (first, last) = (spoke(step), spoke(step + 1));
        if inner == 0. {
            geo.tri(
                center.into(),
                (center + first).into(),
                (center + last).into(),
                color,
            );
        } else {
            quad(
                geo,
                [
                    center + first,
                    center + last,
                    center + last * inner,
                    center + first * inner,
                ],
                color,
            );
        }
    }
}

fn deck(geo: &mut Geo, across: f32, along: f32, width: f32, length: f32, color: u32) {
    panel(
        geo,
        vec3(across, 0., along),
        Vec3::X * width,
        Vec3::NEG_Z * length,
        color,
    );
}

pub fn platform(stage: usize) -> Geo {
    let [hull, plate, track, trim, lamp] = match stage {
        0 => [0x242e49, 0x617493, 0x3f5070, 0xf26531, 0xffdc81],
        1 => [0x132343, 0x346081, 0x223f61, 0x04bcce, 0xa0fff3],
        2 => [0x282947, 0xa4a6c8, 0x545987, 0xff744c, 0x74faff],
        3 => [0x3b2c35, 0x8e6c60, 0x554552, 0xf79a22, 0xffeb95],
        4 => [0x271d4e, 0x7866a8, 0x453675, 0x50ccf4, 0x99fffc],
        5 => [0x301f31, 0x665265, 0x47384b, 0xe14c28, 0xffbc32],
        6 => [0x243657, 0x7a9bb7, 0x426289, 0xef5746, 0xfff2b9],
        _ => [0x27162f, 0x824060, 0x53203f, 0xe32f52, 0xffb285],
    };
    let arrow = if stage == 0 { 0xffedba } else { lamp };
    let mut geometry = Geo::new();
    let geo = &mut geometry;
    let bevel = blend(plate, 0xffffff, 0.4);
    geo.box3([0., -0.48, 0.], [9.96, 0.9, 11.96], hull);
    geo.box3([0., -1.19, 0.], [8.7, 0.52, 10.9], track);
    for side in SIDES {
        let accent = if stage == 4 && side < 0. {
            0xff5db5
        } else {
            trim
        };
        let light = if stage == 4 && side < 0. {
            0xffb9ed
        } else {
            lamp
        };
        geo.box3([side * 4.79, -0.15, 0.], [0.42, 0.3, 11.94], plate);
        deck(geo, side * 4.35, 0., 0.14, 11.9, bevel);
        deck(geo, side * 3.78, 0., 0.14, 11.92, accent);
        deck(geo, side * 2.07, 0., 0.065, 11.92, bevel);
        panel(
            geo,
            vec3(side * 4.986, -0.53, 0.),
            Vec3::NEG_Z * (side * 9.7),
            Vec3::Y * 0.18,
            accent,
        );
        if stage == 0 {
            let end = Vec3::Z * side;
            panel(
                geo,
                end * 5.99 - Vec3::Y * 0.48,
                Vec3::X * side * 6.4,
                Vec3::Y * 0.74,
                track,
            );
            geo.box3([0., -0.97, side * 5.68], [1.53, 0.84, 0.64], DARK);
            panel(
                geo,
                end * 5.997 - Vec3::Y * 0.22,
                Vec3::X * side * 6.36,
                Vec3::Y * 0.18,
                accent,
            );
            for window in -2..=2 {
                let center = vec3(4.993 * side, -0.46, window as f32 * 1.69);
                panel(
                    geo,
                    center,
                    Vec3::NEG_Z * side * 1.16,
                    Vec3::Y * 0.32,
                    light,
                );
            }
            deck(geo, 0., side * 5.73, 3.95, 0.29, accent);
            for mark in -4..=4 {
                panel(
                    geo,
                    vec3(0.43 * mark as f32, 0., 5.41 * side),
                    Vec3::X * 0.22,
                    vec3(0.18, 0., -0.32),
                    GOLD,
                );
            }
        } else {
            geo.box3([0., -0.49, side * 5.98], [6.2, 0.53, 0.04], track);
        }
        for corner in SIDES {
            geo.box3(
                [side * 3.99, -0.66, corner * 5.48],
                [1.23, 0.73, 1.02],
                accent,
            );
            panel(
                geo,
                vec3(side * 3.99, -0.55, corner * 6.),
                Vec3::X * (0.81 * corner),
                Vec3::Y * 0.22,
                light,
            );
            deck(geo, side * 3.01, corner * 5.8, 1.22, 0.22, light);
        }
        for along in [-4., 0., 4.] {
            deck(geo, side * 4.06, along, 0.28, 3.58, light);
            panel(
                geo,
                vec3(side * 3., -0.018, along),
                Vec3::X * 1.36,
                Vec3::NEG_Z * 3.43,
                plate,
            );
            if along > -4. {
                deck(geo, side * 3., along - 1.79, 1.36, 0.09, bevel);
            }
            let center = vec3(3. * side, 0., along);
            match stage {
                1 | 2 => {
                    deck(geo, side * 3.32, along, 0.16, 2.8, light);
                    for step in 0..6 {
                        let tint = if step % 3 == 0 { accent } else { hull };
                        deck(
                            geo,
                            side * 2.86,
                            along + 0.49 * step as f32 - 1.23,
                            0.52,
                            0.25,
                            tint,
                        );
                    }
                }
                4 | 7 => {
                    let axis = Vec3::X * 0.61;
                    let forward = Vec3::NEG_Z * 1.6;
                    ring(geo, center, axis, forward, 0.72, 4, accent);
                    ring(geo, center, axis * 0.49, forward * 0.49, 0., 4, light);
                }
                _ => {
                    for index in 0..4 {
                        let depth = along - 0.64 + index as f32 * 0.4;
                        let tint = if stage == 5 && index % 2 == 0 {
                            lamp
                        } else {
                            hull
                        };
                        panel(
                            geo,
                            vec3(side * 3., 0., depth),
                            vec3(0.8, 0., -0.18 * side),
                            Vec3::NEG_Z * 0.17,
                            tint,
                        );
                    }
                    if stage != 6 && stage != 0 {
                        for offset in [-0.4, 0., 0.4] {
                            let bar = center + vec3(offset, 0., 1.22);
                            panel(geo, bar, Vec3::X * 0.22, vec3(-side * 0.24, 0., -0.4), lamp);
                        }
                    }
                }
            }
        }
    }
    for along in [-4., 0., 4.] {
        panel(
            geo,
            vec3(0., -0.018, along),
            Vec3::X * 3.97,
            Vec3::NEG_Z * 3.82,
            track,
        );
        deck(geo, 0., along - 1.94, 3.97, 0.055, plate);
        if stage == 6 && along == 0. {
            ring(
                geo,
                Vec3::ZERO,
                Vec3::X * 1.68,
                Vec3::NEG_Z * 1.68,
                0.88,
                16,
                lamp,
            );
        }
        for side in SIDES {
            for offset in [-0.56, 0.03] {
                let tip = vec3(0., 0., along + offset);
                panel(
                    geo,
                    tip + vec3(0.49 * side, 0., 0.32),
                    vec3(0.98, 0., 0.64 * side),
                    Vec3::NEG_Z * 0.26,
                    if offset < 0. { arrow } else { bevel },
                );
            }
            if stage == 0 {
                continue;
            }
            for distance in [-1.42, 1.42] {
                deck(geo, side * 1.72, along + distance, 0.24, 0.11, plate);
            }
        }
    }
    geometry
}

pub fn vista(stage: usize) -> Geo {
    let mut geo = Geo::new();
    for side in SIDES {
        match stage {
            0 => railway(&mut geo, side),
            1 => waterfront(&mut geo, side),
            2 => elevator(&mut geo, side),
            3 => mine(&mut geo, side),
            4 => laboratory(&mut geo, side),
            5 => foundry(&mut geo, side),
            6 => fleet(&mut geo, side),
            _ => nerves(&mut geo, side),
        }
    }
    geo
}

fn facade(geo: &mut Geo, center: Vec3, width: f32, height: f32, color: u32) {
    panel(
        geo,
        center,
        Vec3::Z * (width * center.x.signum()),
        Vec3::Y * height,
        color,
    );
}

fn girders(geo: &mut Geo, across: f32, level: f32, frame: u32, edge: u32) {
    geo.box3([across, level, 0.], [1.4, 0.77, 48.], frame);
    geo.box3([across, level - 3.4, 0.], [0.67, 0.46, 48.], frame);
    facade(
        geo,
        vec3(across - 0.73 * across.signum(), level, 0.),
        48.,
        0.2,
        edge,
    );
    for step in 0..12 {
        let rise = if step % 2 == 0 { 1. } else { -1. };
        geo.block(
            [across, level - 1.7, step as f32 * 4. - 22.],
            [0.36, 0.28, 4.86],
            [rise * 0.68, 0., 0.],
            frame,
        );
    }
    for depth in [-18., -6., 6., 18.] {
        geo.box3(
            [across, (level - 15.) * 0.5, depth],
            [1.1, level + 15., 1.1],
            frame,
        );
    }
}

fn towers(geo: &mut Geo, side: f32, neon: bool) {
    let heights = if neon {
        [8., 22., 11., 6., 15., 4.]
    } else {
        [0., 5., 1., -3., 6., 2.]
    };
    for index in 0..6 {
        let level = heights[(index + if side > 0. { 0 } else { 3 }) % 6];
        let center = index as f32 * 8. - 20.;
        let offset = if neon { 14. } else { 24. };
        let depth = offset + ((index * 7) % 5) as f32 * 1.8;
        let across = side * (depth + 3.);
        let (wall, lens) = if neon {
            (
                [0x24527b, 0x363c72, 0x1b3962][index % 3],
                [ICE, 0xff799d, GOLD][index % 3],
            )
        } else {
            ([0x705171, 0x514260, 0x885965][index % 3], 0xffbd66)
        };
        geo.box3(
            [across, (level - 15.) * 0.5, center],
            [6., 15. + level, 7.9],
            wall,
        );
        geo.box3(
            [across, level + 0.56, center + 0.9],
            [3.6, 1.12, 3.8],
            STEEL,
        );
        let face = |rise, along| vec3(side * (depth - 0.04), rise, center + along);
        facade(geo, face(level - 1., 0.), 7.92, 0.36, lens);
        facade(
            geo,
            face((level - 11.) * 0.5, -2.97),
            0.44,
            level + 9.,
            DARK,
        );
        for row in 0..(if neon { 8 } else { 3 }) {
            let height = level - 2.6 - row as f32 * 1.46;
            let tint = if (index + row) % 3 == 1 {
                lens
            } else {
                blend(wall, lens, 0.28)
            };
            facade(geo, face(height, 0.), 3.55, 0.48, tint);
            facade(geo, face(height, 2.86), 0.86, 0.48, tint);
            panel(
                geo,
                vec3(across, height, center + 3.98),
                Vec3::X * 4.,
                Vec3::Y * 0.46,
                tint,
            );
        }
        if index % 2 == 0 && (neon || level <= 3.) {
            geo.box3([across, level + 3., center], [0.23, 4., 0.23], DARK);
            geo.box3([across, level + 5., center], [0.42, 0.5, 0.42], lens);
        }
    }
}

fn railway(geo: &mut Geo, side: f32) {
    towers(geo, side, false);
    girders(geo, side * 11.8, -1.67, 0x413850, 0xff9649);
    for rail in [8.76, 11.87] {
        geo.box3([side * rail, -0.77, 0.], [0.35, 0.88, 48.], DARK);
        geo.box3([side * rail, -0.33, 0.], [0.56, 0.19, 48.], 0xb4b9bc);
        facade(
            geo,
            vec3(side * (rail - 0.19), -0.58, 0.),
            48.,
            0.17,
            0xff9443,
        );
    }
    for step in 0..18 {
        let depth = (step as f32 + 0.5) * 48. / 18. - 24.;
        let center = vec3(side * 10.6, -0.98, depth);
        panel(geo, center, Vec3::X * 4.94, Vec3::NEG_Z * 0.64, STEEL);
        panel(
            geo,
            center + vec3(0., -0.19, 0.32),
            Vec3::X * 4.94,
            Vec3::Y * 0.38,
            DARK,
        );
    }
    let signal = vec3(side * 13.78, 2.91, side * 5.);
    geo.box3((signal - Vec3::Y * 2.33).into(), [0.41, 4.79, 0.42], DARK);
    geo.box3([side * 12.96, -1.55, signal.z], [2.8, 0.49, 0.76], STEEL);
    for rise in [0.15, 0.78] {
        geo.box3([signal.x, rise, signal.z], [0.48, 0.31, 0.48], GOLD);
    }
    geo.box3(signal.into(), [1.91, 3.76, 0.73], 0x1b2035);
    for (rise, color) in [(0.8, 0x8b3840), (-0.8, 0x5bffda)] {
        let lens = signal + vec3(0., rise, 0.42);
        ring(geo, lens, Vec3::X * 0.74, Vec3::Y * 0.74, 0., 8, STEEL);
        ring(
            geo,
            lens + Vec3::Z * 0.03,
            Vec3::X * 0.52,
            Vec3::Y * 0.52,
            0.,
            8,
            color,
        );
        panel(
            geo,
            lens + vec3(0., 0.76, 0.32),
            Vec3::X * 1.65,
            Vec3::NEG_Z * 0.77,
            DARK,
        );
    }
    for edge in SIDES {
        panel(
            geo,
            signal + vec3(edge * 0.86, 0., 0.4),
            Vec3::X * 0.11,
            Vec3::Y * 3.64,
            GOLD,
        );
    }
    for middle in [-12., 12.] {
        let across = side * 12.5;
        geo.box3([across, 1., middle], [1., 14., 0.98], DARK);
        geo.box3([across, 0., middle], [1.09, 10., 0.53], STEEL);
        for height in [5.3, 7.46] {
            geo.box3([across, height, middle], [7.65, 0.53, 0.7], DARK);
            geo.box3(
                [across, height, middle + 0.38],
                [6.92, 0.17, 0.11],
                0xff8d4b,
            );
            for edge in SIDES {
                let line = across + edge * 3.22;
                geo.box3([line, height + 0.55, middle], [0.32, 0.72, 0.36], 0xe0b78a);
                if height > 6. {
                    for direction in SIDES {
                        for step in 0..3 {
                            let point = |index: usize| {
                                let fraction = index as f32 / 3.;
                                vec3(
                                    line,
                                    height + 0.82 - 1.37 * fraction * (2. - fraction),
                                    middle + direction * fraction * 12.,
                                )
                            };
                            let (start, end) = (point(step), point(step + 1));
                            panel(
                                geo,
                                (start + end) * 0.5,
                                (end - start) * side * direction,
                                Vec3::Y * 0.155,
                                DARK,
                            );
                        }
                    }
                }
            }
        }
        geo.box3([across, 8.33, middle], [0.58, 0.77, 0.58], 0xff642a);
        for edge in SIDES {
            geo.block(
                [across + edge * 1.3, 4., middle],
                [0.34, 3.55, 0.37],
                [0., 0., -edge * 0.84],
                DARK,
            );
        }
    }
}

fn waterfront(geo: &mut Geo, side: f32) {
    towers(geo, side, true);
    panel(
        geo,
        vec3(side * 23., -3.3, 0.),
        Vec3::X * 29.,
        Vec3::NEG_Z * 48.,
        0x167b9a,
    );
    for index in 0..32 {
        let distance = 9. + (index * 11 % 47) as f32 * 0.14;
        let length = 1. + (index % 4) as f32 * 0.56;
        let depth = (index * 17 % 43) as f32 - 21.;
        panel(
            geo,
            vec3(distance * side, -3.24, depth),
            Vec3::X * 0.23,
            Vec3::NEG_Z * length,
            [0x2ed7cf, 0x1a517c, 0x68ebe6, 0x2796b5][index % 4],
        );
    }
    for (depth, level, tint) in [(-15., 1.2, 0xff5da2), (1., 3., ICE), (16., 1.4, GOLD)] {
        let center = vec3(side * 11.9, level, depth);
        geo.box3(center.into(), [0.56, 5.8, 6.9], DARK);
        for edge in SIDES {
            let foot = center + vec3(0., -4.6, edge * 2.7);
            geo.box3(foot.into(), [0.38, 5., 0.38], STEEL);
            facade(
                geo,
                center + vec3(-0.31 * side, edge * 2.56, 0.),
                6.55,
                0.21,
                tint,
            );
            facade(
                geo,
                center + vec3(-0.31 * side, 0., edge * 3.16),
                0.2,
                5.,
                tint,
            );
        }
        let glyph = center - Vec3::X * (0.33 * side);
        if depth < 0. {
            ring(
                geo,
                glyph,
                Vec3::Z * side * 1.86,
                Vec3::Y * 1.86,
                0.74,
                10,
                tint,
            );
            facade(geo, glyph, 0.82, 0.82, ICE);
        } else {
            for step in [-1., 0., 1.] {
                for edge in SIDES {
                    let bar = glyph + vec3(0., edge * 0.95, step * 1.58 - 0.44);
                    panel(
                        geo,
                        bar,
                        Vec3::Z * side * 0.63,
                        vec3(0., 1.9, edge * 1.22),
                        tint,
                    );
                }
            }
        }
    }
    girders(geo, side * 19., -1.55, 0x232541, 0xf44a91);
}

fn elevator(geo: &mut Geo, side: f32) {
    for distance in [17., 23.] {
        geo.box3([distance * side, -7., 0.], [1.5, 1.7, 48.], STEEL);
        geo.box3([distance * side, -6., 0.], [0.5, 0.31, 48.], ICE);
    }
    for depth in [-12., 12.] {
        let mast = side * (if depth * side > 0. { 19. } else { 26. });
        geo.box3([mast, 7.5, depth], [4.2, 45., 4.], 0x353964);
        for edge in SIDES {
            geo.box3([mast, 7.5, depth + 2.3 * edge], [5.5, 45., 0.6], 0x9eacce);
            geo.box3(
                [mast - side * 2.12, 7.5, depth + 1.51 * edge],
                [0.15, 45., 0.32],
                ICE,
            );
        }
        for level in [-11., 0., 11., 22.] {
            geo.box3([mast, level, depth], [6.3, 1.27, 6.6], 0x5d669d);
            facade(
                geo,
                vec3(mast - side * 3.18, level, depth),
                6.3,
                0.42,
                0xff884d,
            );
            for edge in SIDES {
                let solar = vec3(mast, level + 4.5, depth + 6.8 * edge);
                facade(geo, solar, 7.9, 6.6, 0x372972);
                for step in -2..=2 {
                    facade(
                        geo,
                        solar + vec3(-side * 0.05, step as f32 * 1.22, 0.),
                        7.5,
                        0.92,
                        0x6e62d4,
                    );
                }
            }
        }
        for step in -4..4 {
            let radial = |index: i32| {
                let (sine, cosine) = (index as f32 * 0.226).sin_cos();
                vec3(side * cosine, sine, 0.)
            };
            let axis = radial(step) + radial(step + 1);
            let center = vec3(0., 0., depth);
            let angle = (step as f32 + 0.5) * side * 0.226;
            geo.block(
                (center + axis * 7.7).into(),
                [2.6, 3.41, 2.6],
                [0., 0., angle],
                if step % 3 == 0 { 0xff7e44 } else { 0xb1cbe4 },
            );
            geo.block(
                (center + axis * 7.).into(),
                [0.45, 3.05, 1.42],
                [0., 0., angle],
                DARK,
            );
            geo.block(
                (center + axis * 6.85).into(),
                [0.32, 2.52, 0.58],
                [0., 0., angle],
                ICE,
            );
        }
    }
}

fn mine(geo: &mut Geo, side: f32) {
    girders(geo, side * 11., -2.25, 0x573542, 0xfeb94a);
    let wall = |index: usize, band: usize| {
        let phase = TAU * (index % 16) as f32 / 16. + side;
        let offset = (phase * 3.).sin() + 0.6 * (phase * 7.).cos();
        let height = 2. + offset * 3.1 + 4. * phase.cos();
        let (distance, rise) = match band {
            0 => (11.3, -14.9),
            1 => (15. + offset, -3.9),
            2 => (18. + offset, height),
            3 => (18.4 + offset, height + 1.1),
            _ => (24.8 + offset, height + 2.4),
        };
        vec3(distance * side, rise, index as f32 * 3. - 24.)
    };
    for index in 0..16 {
        for (band, tint) in [0x8b403a, 0xb75032, 0xffac51, 0xe77832]
            .into_iter()
            .enumerate()
        {
            let mut face = [
                wall(index, band),
                wall(index + 1, band),
                wall(index + 1, band + 1),
                wall(index, band + 1),
            ];
            if side < 0. {
                face.reverse();
            }
            let [start, next, up, end] = face.map(|point| point.to_array());
            geo.tri(start, next, end, tint);
            geo.tri(end, next, up, blend(tint, 0xffdf71, 0.17));
        }
    }
    for (depth, level) in [(-12. * side, 15.), (12. * side, 8.)] {
        let center = vec3(side * 17., level, depth);
        for edge in SIDES {
            geo.block(
                [side * 17., level - 10., depth + edge * 3.1],
                [1.5, 20.8, 1.1],
                [-edge * 0.29, 0., 0.],
                0x563441,
            );
            geo.box3(
                [side * 17., level - 1., depth + edge * 5.8],
                [2.2, 1.62, 2.7],
                0xb85926,
            );
        }
        geo.box3([side * 17., level - 2., depth], [2.6, 0.59, 15.], 0x4a3041);
        let wheel = center - Vec3::X * (side * 1.55);
        for (radius, ratio, tint) in [(4.1, 0.83, 0x583040), (3.4, 0.9, GOLD), (1.2, 0., 0xe66d25)]
        {
            ring(
                geo,
                wheel,
                Vec3::Z * radius * side,
                Vec3::Y * radius,
                ratio,
                16,
                tint,
            );
        }
        for spoke in 0..3 {
            let angle = PI * spoke as f32 / 3.;
            geo.block(
                (wheel + Vec3::X * side * 0.22).into(),
                [0.31, 0.43, 7.65],
                [angle, 0., 0.],
                0x60313b,
            );
        }
        for below in [4., 8., 12., 16.] {
            geo.box3(
                [side * 17., level - below, depth],
                [1.1, 0.59, 1.9 + below * 0.56],
                0xce732d,
            );
            geo.block(
                [side * 17., level - below + 2., depth],
                [0.56, 0.51, (4. + below * 0.52)],
                [0.58, 0., 0.],
                0x6b3430,
            );
        }
    }
    for step in 0..6 {
        let depth = step as f32 * 7. - 17.5;
        let height = (step * 11 % 7) as f32 + 6.;
        let across = side * (25. + height * 0.9);
        geo.tube(
            [across, -15., depth],
            [across, height, depth],
            4.6,
            2.04,
            5,
            0xb24a33,
        );
        geo.tube(
            [across, height, depth],
            [across, height + 2., depth],
            2.19,
            2.16,
            5,
            0xfe9951,
        );
    }
}

fn laboratory(geo: &mut Geo, side: f32) {
    let glow = if side > 0. { ICE } else { 0xff71cc };
    for row in 0..4 {
        let depth = row as f32 * 12. - 18.;
        let twist = side * row as f32 * PI * 0.25;
        let (sine, cosine) = twist.sin_cos();
        let center = vec3(15.9 * side, 4. + sine * 5., depth);
        let normal = vec3(cosine, sine, 0.);
        let tangent = vec3(-sine, cosine, 0.);
        let angles = [0., 0., twist];
        geo.block(center.into(), [6., 6., 6.], angles, 0x332456);
        for outward in [normal, -normal, tangent, -tangent, Vec3::Z, -Vec3::Z] {
            let right = if outward.z == 0. { Vec3::Z } else { normal };
            let up = outward.cross(right);
            for (size, offset, tint) in [
                (5.55, 3.05, glow),
                (4.74, 3.12, 0x7364bc),
                (3.3, 3.2, 0x422f73),
            ] {
                panel(
                    geo,
                    center + outward * offset,
                    right * size,
                    up * size,
                    tint,
                );
            }
            ring(
                geo,
                center + outward * 3.27,
                right * 1.26,
                up * 1.26,
                0.68,
                6,
                glow,
            );
        }
        for index in 0..6 {
            let angle = side * (row as f32 * PI * 0.5 + index as f32 * PI / 12.);
            let (rise, run) = angle.sin_cos();
            let middle = vec3(
                side * 21. + run * 11.5,
                3. + rise * 11.5,
                depth + index as f32 * 2. - 5.,
            );
            geo.block(middle.into(), [1.9, 6.1, 1.84], [0., 0., angle], 0x907ad2);
            geo.block(
                (middle - vec3(run, rise, 0.)).into(),
                [0.31, 5.9, 0.35],
                [0., 0., angle],
                glow,
            );
        }
    }
    for rise in [-10., 17.] {
        geo.box3([side * 13., rise, 0.], [3.3, 1.26, 48.], 0x412969);
        facade(geo, vec3(side * 11.3, rise, 0.), 48., 0.56, glow);
    }
}

fn foundry(geo: &mut Geo, side: f32) {
    let metal = 0x482536;
    for (depth, height) in [(-16., 19.), (0., 10.), (16., 24.)] {
        let across = side * 19.;
        geo.tube(
            [across, -15., depth],
            [across, height, depth],
            5.7,
            3.3,
            7,
            metal,
        );
        for (level, radius) in [(height, 3.75), (height - 2., 3.89), (2., 5.3), (-4., 5.6)] {
            geo.tube(
                [across, level, depth],
                [across, level + 0.76, depth],
                radius,
                radius,
                7,
                0xa84a35,
            );
        }
        geo.tube(
            [across, height + 0.77, depth],
            [across, height + 1., depth],
            3.32,
            3.32,
            6,
            0xff8c23,
        );
        let lip = vec3(side * 11.5, 6. + (depth * side) * 0.19, depth);
        geo.box3((lip + side * Vec3::X * 2.1).into(), [5., 2.6, 4.4], metal);
        geo.box3(
            (lip - Vec3::X * side * 0.18).into(),
            [1.2, 1.96, 3.66],
            0xc2481d,
        );
        for index in 0..5 {
            let stream = lip + vec3(-0.99 * side, 0., index as f32 * 0.64 - 1.28);
            let tint = [0xf23512, 0xff7611, 0xffda45, 0xffa21c, 0xff4316][index];
            let base = vec3(9.35 * side, -10., stream.z);
            let width = Vec3::Z * 0.325 * side;
            quad(
                geo,
                [base - width, base + width, stream + width, stream - width],
                tint,
            );
        }
        geo.ell([side * 10.8, -9.9, depth], [2.2, 1.22, 3.8], 6, 2, 0xffad25);
        for edge in SIDES {
            let line = depth + edge * 5.28;
            geo.tube(
                [across, -15., line],
                [across, height * 0.52, line],
                1.1,
                1.1,
                5,
                0x813b35,
            );
            geo.tube(
                [across, height * 0.52, line],
                [side * 12., height * 0.52, line],
                1.1,
                1.1,
                5,
                0x91423a,
            );
            geo.tube(
                [side * 12., height * 0.52 + 1., line],
                [side * 12., -12., line],
                1.1,
                1.1,
                5,
                metal,
            );
            geo.box3([side * 12., 1., line], [2.39, 0.49, 2.39], 0xf86716);
        }
    }
    panel(
        geo,
        vec3(side * 20., -10., 0.),
        Vec3::X * 23.,
        Vec3::NEG_Z * 48.,
        0xfa6114,
    );
    for step in 0..28 {
        let center = vec3(
            side * (8.73 + (step % 5) as f32),
            -9. + (step * 5 % 13) as f32,
            ((step * 17) % 45) as f32 - 22.,
        );
        facade(geo, center, 0.17, 0.59, 0xffd13c);
    }
}

fn airship(geo: &mut Geo, origin: Vec3, size: f32) {
    let point = |across, rise, depth| origin + vec3(across, rise, depth) * size;
    let stations = [
        (-14., 0.16, 0.22),
        (-9., 2.7, 1.22),
        (-3., 3.2, 2.4),
        (7., 3., 1.92),
        (11., 2., 1.1),
    ];
    let hull = [0xe0ecd6, 0xf9f4cf, 0xafcedb, 0x38608a, 0x233657, 0x30496b];
    for span in stations.windows(2) {
        let rim = |(depth, width, height): (f32, f32, f32), index: usize| {
            let (across, rise) = [
                (1., 0.25),
                (0.74, 1.),
                (-0.74, 1.),
                (-1., 0.25),
                (-0.62, -1.),
                (0.62, -1.),
            ][index % 6];
            point(width * across, height * rise, depth)
        };
        for (index, tint) in hull.into_iter().enumerate() {
            quad(
                geo,
                [
                    rim(span[0], index),
                    rim(span[0], index + 1),
                    rim(span[1], index + 1),
                    rim(span[1], index),
                ],
                tint,
            );
        }
    }
    let mut cabin = |across, rise, depth, dimensions, color| {
        geo.box3(
            point(across, rise, depth).into(),
            (Vec3::from_array(dimensions) * size).into(),
            color,
        );
    };
    cabin(0., 0., 11., [4.1, 2.3, 0.35], DARK);
    cabin(0., 0., -14., [0.36, 0.46, 0.2], 0xff7252);
    cabin(0., 2.48, 1., [3.4, 1.6, 6.], STEEL);
    cabin(0., 3.72, 0.6, [3.86, 0.97, 5.6], 0x153050);
    cabin(0., 3.8, 0.6, [3.95, 0.31, 5.7], ICE);
    cabin(0., 4.34, 0.6, [4.18, 0.41, 5.9], 0xf3f3d6);
    cabin(0., 5.8, 2., [0.26, 3.4, 0.25], DARK);
    cabin(0., 7.14, 2.87, [0.2, 0.72, 1.65], 0xff4035);
    cabin(0., -2.03, -1., [2.7, 1.9, 7.], STEEL);
    cabin(0., -2.7, -1., [2.82, 0.21, 6.7], GOLD);
    for edge in SIDES {
        geo.block(
            point(edge * 4., 0.47, 5.).into(),
            (vec3(5.76, 0.56, 3.) * size).into(),
            [0., -0.31 * edge, 0.],
            0xe1edeb,
        );
        let rotor = edge * 6.;
        for (start, end, radius, tint) in [
            (-0.3, 1., 0.93, 0xec5441),
            (1., 8., 1.27, 0x334872),
            (8., 9., 1.29, 0xeceacb),
            (9., 10., 1.04, 0x168cc3),
            (10., 11., 0.74, ICE),
        ] {
            geo.tube(
                point(rotor, 0.3, start).into(),
                point(rotor, 0.3, end).into(),
                radius * size,
                radius * size,
                6,
                tint,
            );
        }
        geo.block(
            point(edge * 2.09, 2.12, 8.67).into(),
            (vec3(0.54, 5.5, 2.24) * size).into(),
            [0.57, 0., -edge * 0.3],
            0xe64636,
        );
        facade(
            geo,
            point(edge * 3.22, -0.12, 1.),
            10.5 * size,
            0.42 * size,
            ICE,
        );
    }
}

fn fleet(geo: &mut Geo, side: f32) {
    airship(geo, vec3(18. * side, 2. * side, -8. * side), 1.03);
    airship(geo, vec3(27. * side, 6. - 4. * side, 15. * side), 0.56);
    for step in 0..6 {
        let center = vec3(
            side * (16. + (step * 7 % 11) as f32),
            -10. + (step % 3) as f32,
            step as f32 * 8. - 20.,
        );
        geo.ell(center.into(), [7., 3.7, 4.], 7, 3, 0xe6f2fd);
        geo.ell(
            (center + vec3(2. * side, 2., 1.)).into(),
            [4., 2.8, 2.7],
            5,
            2,
            0xfffbe4,
        );
    }
}

fn nerves(geo: &mut Geo, side: f32) {
    for step in 0..8 {
        let depth = step as f32 * 6. - 21.;
        let lift = ((step * 5 + if side > 0. { 2 } else { 0 }) % 7) as f32;
        let point = |across, rise| [side * across, rise, depth];
        let joints = [
            point(11., -13.6),
            point(16., -4.),
            point(17. + lift, 3. + lift),
            point(14. + lift, 9. + lift * 1.9),
            point(9. + lift * 0.56, 10. + lift * 2.3),
        ];
        let widths = [2.85, 2.6, 2.1, 1.45, 0.];
        let nerve = Vec3::from_array(joints[2]) - Vec3::X * side * 1.88;
        geo.ell(nerve.into(), [0.78, 1.49, 0.94], 5, 3, 0xff6344);
        for index in 0..4 {
            geo.tube(
                joints[index],
                joints[index + 1],
                widths[index],
                widths[index + 1],
                5,
                [0x421834, 0x6e1639, 0x892344, 0xff6453][index],
            );
            let offset = |joint: usize| {
                let center = Vec3::from_array(joints[joint]);
                center + vec3(-side * 0.82 * widths[joint], 0., widths[joint] * 0.59)
            };
            let (base, end) = (offset(index), offset(index + 1));
            panel(
                geo,
                (base + end) * 0.5,
                Vec3::Z * (side * 0.43),
                end - base,
                0xff6b5b,
            );
        }
        let bud = vec3(11.4 * side, lift - 4., depth);
        geo.tube(
            (bud - Vec3::Y * 4.1).into(),
            bud.into(),
            0.,
            1.42,
            5,
            0x4c1334,
        );
        geo.tube(
            bud.into(),
            (bud + Vec3::Y * 2.38).into(),
            1.42,
            0.,
            5,
            0xde2451,
        );
        ring(
            geo,
            bud - Vec3::Y * 0.3,
            Vec3::X * 2.2,
            Vec3::NEG_Z * 2.2,
            0.83,
            10,
            0xff805f,
        );
    }
}

fn heading(angle: f32) -> Vec3 {
    let (sine, cosine) = angle.sin_cos();
    vec3(sine, 0., -cosine)
}

fn noise(seed: usize) -> f32 {
    let value = (seed as u32).wrapping_mul(0x9e3779b9);
    let bits = (value ^ (value >> 16)).wrapping_mul(0x7feb352d);
    (bits >> 16) as f32 / 65535.
}

fn stars(geo: &mut Geo, stage: usize, count: usize) {
    for index in 0..count {
        let direction = heading(index as f32 * 2.39996);
        let altitude = noise(index + 31) * 0.9 + 0.05;
        let pole = direction * (1. - altitude * altitude).sqrt() + Vec3::Y * altitude;
        let right = direction.cross(Vec3::Y);
        let up = right.cross(pole);
        let size = 0.24 + noise(index) * 0.47;
        let tint = if index % 4 == 0 {
            0xffe6ae
        } else if stage == 7 {
            0xf898a5
        } else {
            0xb8daff
        };
        let center = pole * 124.;
        if index % 13 == 0 {
            panel(geo, center, right * 2.2, up * 0.39, tint);
            panel(geo, center, right * 0.39, up * 2.88, tint);
        } else {
            panel(geo, center, (right + up) * size, (up - right) * size, tint);
        }
    }
}

fn luminary(geo: &mut Geo, stage: usize) {
    let (angle, height, radius, glow, core) = match stage {
        0 => (-0.36, 27., 14.6, 0xffcf7f, 0xfff7ba),
        1 => (0.28, 35., 13., 0x77e9f2, 0xd3fff8),
        2 => (-0.315, 18., 21.8, 0xff707b, 0xffc194),
        3 => (0.36, 29., 17., 0xff9b44, 0xffefb5),
        4 => (-0.17, 31., 12.5, 0xe794ff, 0xffd0fa),
        5 => (-0.225, 30., 14., 0xff5126, 0xffa136),
        6 => (-0.39, 30., 12.6, 0xa7efff, 0xfffacc),
        _ => (-0.209, 27., 16.2, 0xff6464, 0x301133),
    };
    let ray = heading(angle);
    let right = ray.cross(Vec3::Y);
    let center = ray * (if stage == 2 { 101. } else { 107. }) + Vec3::Y * height;
    let normal = center.normalize();
    let up = right.cross(normal);
    let disc = |geo: &mut Geo, scale: f32, ratio: f32, tint: u32| {
        ring(
            geo,
            center,
            right * (radius * scale),
            up * (radius * scale),
            ratio,
            36,
            tint,
        );
    };
    disc(geo, 1.19, 1.06 / 1.19, blend(glow, colors(stage)[1], 0.5));
    disc(geo, 1.06, 1. / 1.06, glow);
    disc(geo, 1., 0., core);
    if stage == 2 || stage == 4 {
        let slope = if stage == 2 { 0.28 } else { -0.47 };
        let line = (right + up * slope).normalize();
        let vertical = line.cross(normal);
        for (scale, ratio, tint) in [
            (1.62, 0.92, 0xc8a2ef),
            (1.42, 0.86, 0xfbe4e8),
            (1.17, 0.96, 0xfffdf9),
        ] {
            ring(
                geo,
                center,
                line * radius * scale,
                (vertical * 0.21 + normal * 0.47) * radius * scale,
                ratio,
                32,
                tint,
            );
        }
    }
    if stage == 2 || stage == 5 {
        for (position, width) in [(0.53, 0.09), (0.38, 0.04), (-0.25, 0.21), (-0.57, 0.07)] {
            let edge = |level: f32, direction: f32| {
                center - normal * 0.64
                    + radius * (up * level + right * direction * (0.985 - level * level).sqrt())
            };
            let bottom = position - width;
            quad(
                geo,
                [
                    edge(bottom, -1.),
                    edge(bottom, 1.),
                    edge(position, 1.),
                    edge(position, -1.),
                ],
                blend(glow, core, (position + 0.36).max(0.)),
            );
        }
    }
    if stage == 7 {
        disc(geo, 1.45, 0.98, 0xffbd8e);
        for index in 0..32 {
            let (sine, cosine) = (TAU * index as f32 / 32.).sin_cos();
            let axis = right * cosine + up * sine;
            let flank = up * cosine - right * sine;
            let base = center + axis * 17.4;
            let peak = center + axis * (21. + noise(index) * 7.) + flank * 2.;
            geo.tri(
                (base - flank).into(),
                (base + flank).into(),
                peak.into(),
                if index % 3 == 0 { 0xffd28c } else { 0xf97170 },
            );
        }
    }
}

fn wisps(geo: &mut Geo, stage: usize) {
    let [lit, shade] = match stage {
        0 => [0xffeca7, 0xf2ac77],
        1 => [0x87e8ef, 0x429ab9],
        3 => [0xffcc77, 0xf88842],
        5 => [0xdf5130, 0x932d31],
        _ => [0xfffee0, 0xc4eafb],
    };
    for index in 0..37 {
        let angle = index as f32 * 2.4 + 0.29;
        let direction = heading(angle);
        let right = direction.cross(Vec3::Y);
        let size = 0.55 + noise(index + 41);
        let top = 12. + noise(index + 13) * 40.;
        let center = direction * (91. + noise(index + 95) * 8.) + Vec3::Y * top;
        let tint = if top > 36. && stage == 0 {
            0xfff1c6
        } else {
            lit
        };
        let point = |along, height| center + (right * along + Vec3::Y * height) * size;
        if index % 3 == 0 {
            let ridge = [
                (-13., 0.),
                (-9., 1.6),
                (-5., 1.6),
                (-1., 5.2),
                (3., 5.2),
                (6., 2.1),
                (9., 2.1),
                (13., 0.),
            ];
            for span in ridge.windows(2) {
                let [(start, rise), (end, peak)] = [span[0], span[1]];
                quad(
                    geo,
                    [
                        point(start, -0.25),
                        point(end, -0.25),
                        point(end, peak),
                        point(start, rise),
                    ],
                    tint,
                );
            }
            panel(
                geo,
                point(1.5, -0.74),
                right * 17. * size,
                Vec3::Y * 0.98 * size,
                shade,
            );
        } else {
            panel(
                geo,
                center,
                right * (7. + noise(index) * 26.),
                Vec3::Y * size * 0.63,
                tint,
            );
            panel(
                geo,
                point(4.2, -1.2),
                right * 8. * size,
                Vec3::Y * size * 0.46,
                shade,
            );
        }
    }
}

fn ridges(geo: &mut Geo, stage: usize) {
    let [light, shadow, base] = match stage {
        0 => [0xf59b67, 0xc36660, 0x804c68],
        1 => [0x51bbd0, 0x3592ae, 0x36638e],
        2 => [0x9263ad, 0x634a95, 0x373161],
        3 => [0xffac50, 0xd66735, 0x9e4337],
        4 => [0xbd9efc, 0x8646af, 0x532c85],
        5 => [0xd74527, 0x892037, 0x491535],
        6 => [0xf3fdec, 0x9ee4fd, 0x609ed7],
        _ => [0xd94b64, 0x791b49, 0x421434],
    };
    for layer in 0..2 {
        let radius = 100. - layer as f32 * 17.;
        let profile = |index: usize| {
            let step = index % 88;
            let angle = TAU * step as f32 / 88.;
            let seed = step + stage * 7 + layer * 103;
            let wave = 0.5 + 0.27 * (angle * 6. + layer as f32).cos() + 0.23 * (angle * 9.).sin();
            let height = match stage {
                1 => 6. + wave * 9.,
                2 => -7. + wave * 4.,
                3 => 10. + wave * 16.,
                5 => 8. + wave * 24.,
                6 => wave * 10. - 2.,
                7 => 6. + wave * 19.,
                _ => 7. + wave * 13.,
            };
            let amount = if stage == 7 {
                noise(seed) * 1.4
            } else {
                0.32 + 0.68 * noise(seed)
            };
            let level = height * amount - 7. * layer as f32;
            let axis = heading(angle);
            let tip = axis * radius + Vec3::Y * level;
            let rock = axis * (radius - 8. - noise(seed + 11) * 7.) - Vec3::Y * 17.;
            (tip, rock)
        };
        for index in 0..88 {
            let (start, foot) = profile(index);
            let (end, next) = profile(index + 1);
            let highlight = if start.y < end.y { light } else { shadow };
            let color = blend(highlight, base, 0.48 * layer as f32 + 0.22 * noise(index));
            let slope =
                foot.lerp(next, 0.4).lerp(start, 0.36) - heading(TAU * index as f32 / 88.) * 2.;
            geo.tri(
                start.into(),
                foot.into(),
                slope.into(),
                blend(color, base, 0.35),
            );
            geo.tri(start.into(), slope.into(), end.into(), color);
            geo.tri(
                slope.into(),
                next.into(),
                end.into(),
                blend(color, base, 0.64),
            );
            geo.tri(slope.into(), foot.into(), next.into(), base);
        }
    }
}

fn basin(geo: &mut Geo, stage: usize) {
    let [deep, far, ripple, flash] = match stage {
        0 => [0x453251, 0x925362, 0xc87661, 0xffae63],
        1 => [0x123a70, 0x228baa, 0x2ccfd2, 0x9bfef0],
        2 => [0x080c28, 0x342565, 0x6545bd, 0xee8fa0],
        3 => [0x8d3836, 0xce5f34, 0xf98131, 0xffc771],
        4 => [0x201442, 0x503589, 0x9876ff, 0xffb0fb],
        5 => [0xa62c21, 0xf45115, 0xff9321, 0xffde5f],
        6 => [0x538dc8, 0xffdbbe, 0x9fdffe, 0xffffdf],
        _ => [0x280d28, 0x5d1639, 0xd4204a, 0xff6149],
    };
    let floor = Vec3::NEG_Y * 17.;
    let point = |band: usize, step: usize| {
        let index = step % 48;
        let radius = [0., 21., 47., 71., 110.][band];
        let distance = if (1..4).contains(&band) {
            radius + 8. * noise(index + band * 31)
        } else {
            radius
        };
        floor + heading((index as f32 + band as f32 * 0.4) * TAU / 48.) * distance
    };
    for step in 0..48 {
        for band in 0..4 {
            let color = blend(deep, far, band as f32 * 0.22 + noise(step + band) * 0.28);
            let [inner, outer, next, last] = [
                point(band, step),
                point(band + 1, step),
                point(band + 1, step + 1),
                point(band, step + 1),
            ];
            geo.tri(inner.into(), outer.into(), next.into(), color);
            if band > 0 {
                geo.tri(
                    inner.into(),
                    next.into(),
                    last.into(),
                    blend(color, ripple, 0.08),
                );
            }
        }
    }
    if stage == 4 || stage == 2 {
        for distance in [8., 17., 32., 58.] {
            ring(
                geo,
                floor + Vec3::Y * 0.14,
                Vec3::X * distance,
                Vec3::NEG_Z * distance,
                0.974,
                24,
                ripple,
            );
        }
        for step in 0..16 {
            let direction = heading(step as f32 * PI / 8.);
            panel(
                geo,
                floor + direction * 40. + Vec3::Y * 0.27,
                direction.cross(Vec3::Y) * 0.18,
                direction * 74.,
                flash,
            );
        }
    } else {
        for index in 0..99 {
            let axis = heading(index as f32 * 2.4);
            let dist = 9. + noise(index + 3) * 58.;
            let size = 3. + noise(index + 68) * 10.;
            let center = floor + axis * dist + Vec3::Y * (0.15 + 0.06 * (index % 5) as f32);
            let right = axis.cross(Vec3::Y);
            let along = if stage == 7 {
                axis + right * 0.35
            } else {
                right + axis * 0.14
            };
            let width = if stage == 5 { 2.9 } else { 0.84 };
            let tint = if index % 4 == 0 { flash } else { ripple };
            geo.tri(
                (center - along * size).into(),
                (center + along * size * 0.57).into(),
                (center + axis * width - right * 0.52).into(),
                tint,
            );
        }
    }
}

fn skyline(geo: &mut Geo, stage: usize) {
    let [wall, shade, lit, signal] = match stage {
        0 => [0x815569, 0x614865, 0xf6ac62, 0xffda75],
        1 => [0x307f9f, 0x295078, 0x6ff6e8, 0xff8da6],
        _ => [0x741e37, 0x441433, 0xff6631, 0xffab34],
    };
    for index in 0..55 {
        let angle = index as f32 * TAU / 55.;
        if stage == 0 && angle.sin().abs() < 0.66 {
            continue;
        }
        let axis = heading(angle);
        let right = axis.cross(Vec3::Y);
        let base = axis * (69. + noise(index) * 7.);
        let width = 4.2 + noise(index + 51) * 5.;
        let height = match stage {
            0 => -3. + noise(index + 71) * 9.,
            1 => noise(index + 6) * 18.,
            _ => noise(index) * 11.,
        };
        let tint = blend(wall, shade, noise(index + 7));
        let face = |geo: &mut Geo, horizontal, vertical, breadth, rise, depth, color| {
            panel(
                geo,
                base + Vec3::Y * vertical + right * horizontal - axis * depth,
                right * breadth,
                Vec3::Y * rise,
                color,
            );
        };
        face(geo, 0., (height - 17.) * 0.5, width, height + 17., 0., tint);
        face(
            geo,
            width * 0.34,
            (height - 17.) * 0.5,
            width * 0.32,
            height + 17.,
            0.4,
            shade,
        );
        face(geo, -0.47, height + 0.68, width * 0.61, 1.36, 0., tint);
        if index % 3 == 2 {
            face(geo, 0., height + 3.4, 0.37, 4.3, 0., shade);
            face(geo, 0., height + 5.6, 0.78, 0.65, 0.1, signal);
        }
        for row in 0..(if stage == 1 { 5 } else { 3 }) {
            let windows = if (index + row) % 3 == 1 { signal } else { lit };
            face(
                geo,
                -width * 0.16,
                height - 1.4 - row as f32 * 2.,
                if row % 3 == 0 { width * 0.53 } else { 1.47 },
                0.53,
                0.57,
                windows,
            );
        }
    }
}

fn terminal(geo: &mut Geo) {
    for direction in SIDES {
        for side in SIDES {
            for step in 0..7 {
                let along = direction * 46.3;
                let across = side * (6.4 + step as f32 * 5.65);
                let height = if side * direction > 0. {
                    [5.6, 7.2, 6.9, 4.7, 5.2, 7.8, 4.9][step]
                } else {
                    [5.3, 6.8, 6.4, 7.1, 5.4, 4.5, 6.7][step]
                };
                let face = |offset, rise, layer| {
                    vec3(across + offset * side, rise, along - direction * layer)
                };
                let tint = blend(
                    0x654868,
                    0xc17e70,
                    noise(step + if side > 0. { 8 } else { 19 }),
                );
                let ridge = |offset, rise| face(offset, rise, rise * (-0.31));
                quad(
                    geo,
                    [
                        ridge(-2.83, -17.),
                        ridge(2.83, -17.),
                        ridge(2.83, height),
                        ridge(-2.83, height),
                    ],
                    tint,
                );
                let roof = 0.48 + noise(step + 11);
                panel(
                    geo,
                    face(0.2, height + roof * 0.5, -height * 0.31),
                    Vec3::X * 3.74,
                    Vec3::Y * roof,
                    tint,
                );
                if step == 2 || step == 5 {
                    panel(
                        geo,
                        face(0.52, height + 1.88, -height * 0.31),
                        Vec3::X * 0.21,
                        Vec3::Y * 3.76,
                        0x52395c,
                    );
                    panel(
                        geo,
                        face(0.52, height + 3.77, -height * 0.31),
                        Vec3::X * 0.48,
                        Vec3::Y * 0.45,
                        0xffad5d,
                    );
                }
                for level in [1.1, 3., 4.9] {
                    let stripe = ridge(if step % 2 == 0 { -0.6 } else { 0.46 }, height - level)
                        - Vec3::Z * direction * 0.35;
                    panel(
                        geo,
                        stripe,
                        Vec3::X * if level < 2. { 3.5 } else { 1.4 },
                        Vec3::Y * 0.36,
                        0xffbf72,
                    );
                }
            }
        }
    }
}

fn pylons(geo: &mut Geo, stage: usize) {
    let count = if stage == 1 { 7 } else { 12 };
    for index in 0..count {
        let angle = TAU * (index as f32 + 0.5) / count as f32;
        let axis = heading(angle);
        let right = axis.cross(Vec3::Y);
        let height = match stage {
            0 => 7. + 9. * noise(index + 13),
            1 => 19. + noise(index) * 13.,
            _ => 9. + noise(index + 4) * 17.,
        };
        let center = axis * 66. + Vec3::Y * height;
        let [main, rim, glow] = match stage {
            0 => [0x49395a, 0xb36566, 0xffbf68],
            1 => [0x224774, 0x386c97, 0x75fff6],
            _ => [0x54152e, 0x922336, 0xff8b26],
        };
        let width = if stage == 1 { 8.8 } else { 3.4 };
        let shaft = height + 17.;
        let top = |offset, level, depth| center + right * offset + Vec3::Y * level - axis * depth;
        panel(
            geo,
            top(0., -shaft * 0.5, 0.),
            right * width,
            Vec3::Y * shaft,
            main,
        );
        panel(
            geo,
            top(-width * 0.38, -shaft * 0.5, 0.52),
            right * width * 0.24,
            Vec3::Y * shaft,
            rim,
        );
        for offset in [0., -4., -8.] {
            panel(
                geo,
                top(0., offset, 0.89),
                right * width * 1.52,
                Vec3::Y * 1.64,
                main,
            );
            panel(
                geo,
                top(-0.41, offset + 0.19, 1.34),
                right * width * 1.25,
                Vec3::Y * 0.43,
                glow,
            );
        }
        if stage == 5 {
            for cloud in 0..3 {
                let plume = top(cloud as f32 * 2.5 + 2., 2. + cloud as f32 * 3., 0.);
                ring(
                    geo,
                    plume,
                    right * (3.6 + cloud as f32),
                    Vec3::Y * 2.6,
                    0.,
                    5,
                    0x6a2236,
                );
            }
        } else {
            panel(geo, top(0., 3., 0.), right * 0.44, Vec3::Y * 6., main);
            panel(geo, top(0., 6., 0.), right * 0.94, Vec3::Y * 0.98, glow);
        }
        if stage == 0 && index % 6 != 5 {
            let next = heading(angle + TAU / count as f32) * 66.
                + Vec3::Y * (7. + 9. * noise((index + 1) % count + 13));
            let cable = |step: usize| {
                let along = step as f32 / 6.;
                center.lerp(next, along) - Vec3::Y * (4. + 21. * along * (1. - along))
            };
            for step in 0..6 {
                let (start, end) = (cable(step), cable(step + 1));
                panel(geo, (start + end) * 0.5, end - start, Vec3::Y * 0.31, main);
            }
        }
    }
}

fn orbit(geo: &mut Geo, stage: usize) {
    if stage == 2 {
        let pole = vec3(0.17, 1., -0.14).normalize();
        let (right, up) = pole.any_orthonormal_pair();
        for (radius, width, tint) in [
            (87., 0.97, 0x241d55),
            (85., 0.99, 0xff9c7b),
            (78., 0.98, 0xab97f2),
        ] {
            ring(
                geo,
                Vec3::Y * 33.,
                right * radius,
                up * radius,
                width,
                48,
                tint,
            );
        }
        for index in 0..8 {
            let direction = heading(index as f32 * PI * 0.25 + 0.32);
            let along = direction.cross(Vec3::Y);
            let hub = direction * 74. + Vec3::Y * (7. + 41. * noise(index + 9));
            panel(geo, hub, along * 23., Vec3::Y * 1.4, 0x241946);
            for side in SIDES {
                let array = hub + along * (8. * side);
                panel(geo, array, along * 9., Vec3::Y * 5.6, 0x392977);
                for step in -1..=1 {
                    panel(
                        geo,
                        array + along * step as f32 * 2.77 - direction * 0.47,
                        along * 2.4,
                        Vec3::Y * 4.92,
                        0x695bbe,
                    );
                }
            }
            ring(
                geo,
                hub - direction * 0.4,
                along * 2.88,
                Vec3::Y * 4.,
                0.,
                6,
                0xf3ded8,
            );
            ring(
                geo,
                hub - direction,
                along * 2.08,
                Vec3::Y * 2.95,
                0.,
                6,
                0x473774,
            );
        }
    } else {
        for index in 0..12 {
            let direction = heading(index as f32 * PI / 6. + 0.21);
            let right = direction.cross(Vec3::Y);
            let center = direction * 81. + Vec3::Y * (19. + noise(index) * 15.);
            let accent = if index % 2 == 0 { 0x9ffffb } else { 0xff8de0 };
            let spin = index as f32 * 0.31;
            let (sine, cosine) = spin.sin_cos();
            let edge = right * cosine + Vec3::Y * sine;
            let up = Vec3::Y * cosine - right * sine;
            for (radius, ratio, tint) in [
                (14., 0.81, 0x643187),
                (11.3, 0.94, accent),
                (7.9, 0.88, 0x773aa8),
                (5.2, 0., 0x512471),
                (2.5, 0., accent),
            ] {
                ring(
                    geo,
                    center - direction * (14. - radius) * 0.2,
                    edge * radius,
                    up * radius,
                    ratio,
                    6,
                    tint,
                );
            }
            let height = center.y + 17.;
            panel(
                geo,
                center - Vec3::Y * height * 0.5 + direction,
                right * 1.64,
                Vec3::Y * height,
                0x5e337a,
            );
            for step in 0..5 {
                panel(
                    geo,
                    center + Vec3::Y * (16. + step as f32 * 4.),
                    right * (14. - step as f32 * 2.),
                    Vec3::Y * 0.92,
                    accent,
                );
            }
        }
    }
}

fn badlands(geo: &mut Geo) {
    for index in 0..31 {
        let angle = index as f32 * 2.4 + 0.28;
        let direction = heading(angle);
        let right = direction.cross(Vec3::Y);
        let center = direction * (69. + noise(index) * 12.);
        let scale = if direction.z < 0. {
            (direction.x.abs() * 3.8).min(1.)
        } else {
            1.
        };
        let height = 3. + scale * (4. + noise(index + 38) * 14.);
        let width = 2.45 + noise(index + 45) * 7.6;
        let edge = |level: f32, scale: f32, offset: f32| {
            center + right * width * scale + Vec3::Y * level - direction * offset
        };
        let slopes = [
            (-17., 1.4),
            (-4., 0.83),
            (height - 3., 0.55),
            (height - 2., 0.64),
            (height, 0.61),
        ];
        for (layer, span) in slopes.windows(2).enumerate() {
            let (low, base) = span[0];
            let (high, top) = span[1];
            let [sand, shade] = if layer == 2 {
                [0xffb44f, 0xdd7331]
            } else {
                [0xe67432, 0xa84b34]
            };
            for (start, end, front, back, tint) in [
                (-1., -0.6, 0., 1., sand),
                (-0.6, 0.32, 1., 1., shade),
                (0.32, 1., 1., 0., 0x8f3833),
            ] {
                quad(
                    geo,
                    [
                        edge(low, base * start, front),
                        edge(low, base * end, back),
                        edge(high, top * end, back),
                        edge(high, top * start, front),
                    ],
                    tint,
                );
            }
        }
        for step in 0..3 {
            let length = 5. + noise(index + step) * 11.;
            panel(
                geo,
                edge(step as f32 * 1.37 + 9. * noise(index + 17) - 8., -0.9, 3.),
                right * length,
                Vec3::Y * 0.6,
                0xee8636,
            );
        }
    }
}

fn cloud_sea(geo: &mut Geo) {
    for index in 0..40 {
        let direction = heading(TAU * index as f32 / 40.);
        let right = direction.cross(Vec3::Y);
        let center =
            direction * (70. + noise(index + 27) * 12.) - Vec3::Y * (3. + noise(index) * 6.);
        let width = 8. + noise(index) * 8.;
        for (shift, depth, tint) in [
            (0., 0., 0xfff8da),
            (-2.7, 1.6, 0xc9ebff),
            (-7.8, 3.1, 0x98d7fb),
        ] {
            let point = |step: usize| {
                let (sine, cosine) = (PI * step as f32 / 6.).sin_cos();
                let rise = (shift + sine * (4. + noise(index + 1) * 9.)).max(-17. - center.y);
                center + right * (cosine * width) + Vec3::Y * rise - direction * depth
            };
            let foot = point(0).with_y(-17.);
            for step in 0..6 {
                geo.tri(
                    foot.into(),
                    point(step).into(),
                    point(step + 1).into(),
                    tint,
                );
            }
            geo.tri(
                foot.into(),
                point(6).into(),
                point(6).with_y(-17.).into(),
                tint,
            );
        }
    }
    for index in 0..10 {
        let axis = heading(index as f32 * TAU / 10. + 0.3);
        let right = axis.cross(Vec3::Y);
        let center = axis * 77. + Vec3::Y * (11. + noise(index + 18) * 20.);
        let size = 0.47 + noise(index + 9) * 0.69;
        let point = |along, rise, depth| {
            center + size * (right * along + Vec3::Y * (rise + 0.13 * along) - axis * depth)
        };
        for (layer, width, height, rise, tint) in [
            (0., 28., 0.72, -0.81, 0xe1f8ff),
            (0., 20., 0.4, -1.85, 0xffffff),
            (0.4, 7., 2., 2.1, 0x426582),
            (0.4, 0.5, 4., 4., 0x426582),
            (0.4, 7.6, 1.3, -2.5, 0x365886),
            (0.8, 9., 0.47, 0., ICE),
        ] {
            panel(
                geo,
                point(if layer == 0. { -17. } else { 0. }, rise, layer),
                size * (right + Vec3::Y * 0.13) * width,
                Vec3::Y * size * height,
                tint,
            );
        }
        for (upper, lower, short, long, tint) in
            [(1.6, 0., 8., 13., 0x7495ad), (0., -2., 13., 6., 0x334a71)]
        {
            quad(
                geo,
                [
                    point(-short, upper, 0.21),
                    point(-long, lower, 0.21),
                    point(long, lower, 0.21),
                    point(short, upper, 0.21),
                ],
                tint,
            );
        }
    }
}

fn spires(geo: &mut Geo) {
    for index in 0..31 {
        let axis = heading(index as f32 * TAU / 31. + 0.21);
        let right = axis.cross(Vec3::Y);
        let root = axis * 74. - Vec3::Y * 17.;
        let exposure = if axis.z < 0. {
            (axis.x.abs() * 3.2).min(1.)
        } else {
            1.
        };
        let height = 13. + exposure * (9. + noise(index + 3) * 25.);
        let slant: f32 = if index % 2 == 0 { 1. } else { -1. };
        let point = |across: f32, rise, depth| {
            root + right * (slant * across) + Vec3::Y * (rise * height) - axis * depth
        };
        let ridge = [
            (-8.0_f32, 8., 0.),
            (-5., 5., 0.4),
            (-1., 6., 0.77),
            (5., 7., 0.98),
            (9., 9.16, 1.04),
        ];
        for span in ridge.windows(2) {
            let (left, right, bottom) = span[0];
            let (west, east, top) = span[1];
            for (start, end, push, tint) in [
                (0., 0.31, 0., 0x762042),
                (0.31, 1., 0., 0x401337),
                (0.26, 0.33, 0.47, 0xff625d),
            ] {
                let base = |along| point(left + (right - left) * along, bottom, push);
                let crown = |along| point(west + (east - west) * along, top, push);
                quad(
                    geo,
                    [base(start), base(end), crown(end), crown(start)],
                    tint,
                );
            }
        }
    }
}

pub fn horizon(stage: usize) -> Geo {
    let mut geo = Geo::new();
    if matches!(stage, 2 | 4 | 7) {
        stars(&mut geo, stage, if stage == 4 { 116 } else { 218 });
    } else {
        wisps(&mut geo, stage);
    }
    luminary(&mut geo, stage);
    ridges(&mut geo, stage);
    basin(&mut geo, stage);
    match stage {
        0 | 1 | 5 => {
            skyline(&mut geo, stage);
            if stage == 0 {
                terminal(&mut geo);
            }
            pylons(&mut geo, stage);
        }
        2 | 4 => orbit(&mut geo, stage),
        3 => badlands(&mut geo),
        6 => cloud_sea(&mut geo),
        _ => spires(&mut geo),
    }
    geo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_meshes_fit_handheld_budgets() {
        for stage in 0..8 {
            for (kind, count, limit) in [
                ("platform", platform(stage).count(), 340),
                ("vista", vista(stage).count(), 2300),
                ("horizon", horizon(stage).count(), 2800),
            ] {
                assert!(
                    (1..=limit).contains(&count),
                    "stage {stage} {kind}: {count} triangles"
                );
            }
        }
    }
}
