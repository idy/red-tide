use super::*;
use crate::game::convoy::{
    self, Patrol, Press, BEAM_WIDTH, BLADE, PATROL, PRESS_DEPTH, PRESS_WIDTH,
};

const SNOW: u32 = 0xe3f7ff;
const FROST: u32 = 0x99cef2;
const STEEL: u32 = 0x4d6085;
const INK: u32 = 0x171d35;
const AMBER: u32 = 0xff971e;
const SIGNAL: u32 = 0xff2432;
const FLANKS: [f32; 2] = [-1., 1.];
const TILE: f32 = 48.;

fn paint(geo: &mut Geo, center: [f32; 3], width: f32, length: f32, color: u32) {
    let [across, height, depth] = center;
    let left = across - width * 0.5;
    let right = across + width * 0.5;
    let front = depth - length * 0.5;
    let back = depth + length * 0.5;
    geo.quad(
        [left, height, front],
        [left, height, back],
        [right, height, back],
        [right, height, front],
        color,
    );
}

fn panel(geo: &mut Geo, center: [f32; 3], width: f32, height: f32, color: u32) {
    let [across, level, depth] = center;
    let left = across - width * 0.5;
    let right = across + width * 0.5;
    let bottom = level - height * 0.5;
    let top = level + height * 0.5;
    geo.quad(
        [left, bottom, depth],
        [right, bottom, depth],
        [right, top, depth],
        [left, top, depth],
        color,
    );
}

fn hazard(geo: &mut Geo, center: [f32; 3], count: usize, pitch: f32, height: f32) {
    let [across, level, depth] = center;
    for index in 0..count {
        let left = across + (index as f32 - count as f32 * 0.5) * pitch;
        let bottom = level - height * 0.5;
        let top = bottom + height;
        geo.quad(
            [left, bottom, depth],
            [left + pitch * 0.51, bottom, depth],
            [left + pitch, top, depth],
            [left + pitch * 0.49, top, depth],
            INK,
        );
    }
}

fn deck(mine: bool) -> Geo {
    let mut geo = Geo::new();
    let trim = if mine { AMBER } else { SIGNAL };
    geo.box3([0., -0.52, 0.], [10.3, 1.04, 36.], INK);
    geo.box3([0., -1.25, 0.], [8.9, 0.62, 34.], 0x303351);
    panel(&mut geo, [0., -0.52, 18.02], 8.1, 0.7, STEEL);
    hazard(&mut geo, [0., -0.52, 18.05], 8, 0.76, 0.62);
    paint(
        &mut geo,
        [0., 0.009, 0.],
        10.24,
        35.95,
        if mine { 0x354568 } else { 0x426083 },
    );
    for index in 0..6 {
        let depth = index as f32 * 6. - 15.;
        paint(
            &mut geo,
            [0., 0.015, depth],
            6.45,
            5.86,
            if mine { 0x506280 } else { 0x283c60 },
        );
        for sign in FLANKS {
            paint(
                &mut geo,
                [sign * 3.87, 0.019, depth],
                1.04,
                5.84,
                if mine { 0x283047 } else { 0x8caac3 },
            );
            paint(
                &mut geo,
                [sign * 4.75, 0.019, depth],
                0.54,
                5.84,
                if mine { SNOW } else { trim },
            );
            for notch in 0..4 {
                paint(
                    &mut geo,
                    [sign * 3.87, 0.027, depth - 1.75 + notch as f32 * 1.2],
                    0.72,
                    0.25,
                    if mine { 0x617393 } else { 0x415478 },
                );
            }
            let point = sign * 1.12;
            geo.quad(
                [0., 0.024, depth - 0.55],
                [0., 0.024, depth - 0.15],
                [point, 0.024, depth + 0.35],
                [point, 0.024, depth - 0.05],
                if mine { GOLD } else { PAPER },
            );
            if mine {
                let peak = [
                    sign * 5.08,
                    0.21 + 0.28 * (depth * 0.62 + sign).sin().abs(),
                    depth + sign * 0.62,
                ];
                let edge = [sign * 4.15, 0.035, depth - 0.1];
                let rear = [sign * 5.15, 0.025, depth + 3.];
                let front = [sign * 5.15, 0.025, depth - 3.];
                geo.tri(edge, peak, front, SNOW);
                geo.tri(edge, rear, peak, FROST);
                geo.tri(front, peak, rear, 0x7e9fc9);
            }
        }
    }
    paint(&mut geo, [0., 0.03, -17.64], 10.24, 0.38, ICE);
    for sign in FLANKS {
        paint(
            &mut geo,
            [sign * 3.21, 0.03, 0.],
            0.13,
            35.96,
            if mine { FROST } else { ICE },
        );
        paint(&mut geo, [sign * 4.35, 0.032, 0.], 0.18, 35.98, trim);
        geo.box3([sign * 4.59, -0.49, 17.99], [1.08, 0.92, 0.44], trim);
        panel(&mut geo, [sign * 4.59, -0.46, 18.23], 0.76, 0.44, PAPER);
        if mine {
            geo.box3([sign * 3.35, -2., 0.], [0.52, 1.22, 36.1], 0x233559);
            geo.box3([sign * 3.35, -2.46, 0.], [0.72, 0.3, 36.15], STEEL);
        } else {
            geo.tube(
                [sign * 4.52, -1.31, -14.],
                [sign * 4.52, -1.31, 15.6],
                0.86,
                1.24,
                6,
                0xc2dcf0,
            );
            geo.tube(
                [sign * 4.52, -1.31, 15.6],
                [sign * 4.52, -1.31, 16.8],
                1.1,
                0.84,
                6,
                INK,
            );
            geo.tube(
                [sign * 4.52, -1.31, 16.85],
                [sign * 4.52, -1.31, 19.],
                0.75,
                0.1,
                6,
                ICE,
            );
            for depth in [-10., 7.8] {
                geo.box3([sign * 5.92, -0.01, depth], [1.55, 1.79, 5.8], 0x93364e);
                geo.box3([sign * 5.92, 0.83, depth], [1.63, 0.27, 5.94], FIRE);
                for shift in [-0.45, 0., 0.45] {
                    panel(
                        &mut geo,
                        [sign * 5.92 + shift, 0., depth + 2.91],
                        0.26,
                        1.43,
                        0xd64035,
                    );
                }
            }
        }
    }
    geo
}

fn spindrift(mine: bool) -> Geo {
    let mut geo = Geo::new();
    for index in 0..if mine { 72 } else { 22 } {
        let across = (index * 77 % 131) as f32 * 0.17 - 11.1;
        let level = ((index * 59 + 3) % 113) as f32 * 0.11 - 4.75;
        let slant = if mine { 0.32 } else { 0.06 };
        let length = if mine { 0.69 } else { 4.9 };
        for repeat in -2..=1 {
            let depth = (index * 137 % 109) as f32 * 0.22 + repeat as f32 * 24.;
            geo.tri(
                [across, level, depth],
                [across + 0.087, level + 0.08, depth],
                [across + slant, level - 0.18, depth + length],
                SNOW,
            );
        }
    }
    geo
}

fn rail_line() -> Geo {
    let mut geo = Geo::new();
    for sign in FLANKS {
        let edge = sign * 13.72;
        let mast = sign * 14.6;
        geo.box3([edge, -1.52, 0.], [0.7, 1.45, TILE], 0x3c5175);
        paint(&mut geo, [edge, -0.79, 0.], 0.84, TILE, SNOW);
        for tier in [3.75, 5.1] {
            geo.quad(
                [mast, tier, -24.],
                [mast, tier, 24.],
                [mast, tier + 0.08, 24.],
                [mast, tier + 0.08, -24.],
                INK,
            );
        }
        for along in [-12., 12.] {
            geo.block(
                [mast, 1.1, along],
                [0.64, 8.4, 0.47],
                [0., 0., -sign * 0.07],
                0x273652,
            );
            geo.box3([mast - sign * 0.86, 5., along], [3.3, 0.64, 0.9], AMBER);
            geo.box3([mast - sign * 0.86, 5.35, along], [3.4, 0.17, 1.1], SNOW);
            geo.block(
                [mast - sign * 0.98, 4.02, along],
                [0.24, 2.45, 0.28],
                [0., 0., sign * 0.84],
                STEEL,
            );
            geo.box3([edge, 0.06, along], [0.88, 1.85, 0.73], 0xc83032);
            panel(&mut geo, [edge, 0.06, along + 0.38], 0.75, 0.83, PAPER);
            geo.tri(
                [mast, 4.6, along],
                [mast, 2.8, along],
                [mast, 3.62, along + 5.5],
                FIRE,
            );
            for tick in 0..5 {
                let depth = along - 9.6 + tick as f32 * 4.8;
                geo.quad(
                    [edge - sign * 0.36, -0.86, depth],
                    [edge - sign * 0.36, -1.57, depth + 0.89],
                    [edge - sign * 0.36, -1.57, depth + 2.08],
                    [edge - sign * 0.36, -0.86, depth + 1.19],
                    GOLD,
                );
            }
        }
    }
    geo
}

fn lens(geo: &mut Geo, radius: f32) {
    for (near, far, outer, inner, color) in [
        (0., 0.17, 1.18, 1., INK),
        (0.17, 0.22, 1., 0.78, 0xff2635),
        (0.22, 0.28, 0.78, 0.57, AMBER),
        (0.28, 0.33, 0.57, 0., 0xfffc96),
    ] {
        let point = |index: usize, width: f32, depth: f32| {
            let (sine, cosine) = (TAU * (index % 8) as f32 / 8.).sin_cos();
            [cosine * width * radius, sine * width * radius, depth]
        };
        for index in 0..8 {
            let start = point(index, outer, near);
            let end = point(index + 1, outer, near);
            if inner == 0. {
                geo.tri(start, end, [0., 0., far], color);
            } else {
                geo.quad(
                    start,
                    end,
                    point(index + 1, inner, far),
                    point(index, inner, far),
                    color,
                );
            }
        }
    }
    panel(geo, [0., 0., 0.34], radius * 0.63, radius * 0.63, 0xffffff);
}

fn plough() -> Geo {
    let mut geo = Geo::new();
    geo.box3([0., -0.67, -1.73], [3.66, 1.15, 3.78], 0x27334c);
    geo.block(
        [0., 0.1, -1.46],
        [2.89, 2.14, 2.45],
        [-0.21, 0., 0.],
        0xdd5020,
    );
    geo.block([0., 0.47, -0.36], [2.7, 1.16, 0.32], [-0.29, 0., 0.], INK);
    geo.box3([0., 1.19, -1.42], [3.29, 0.31, 2.88], AMBER);
    geo.box3([0., 1.38, -1.4], [3.31, 0.13, 2.92], SNOW);
    for sign in FLANKS {
        geo.block(
            [sign * 0.68, 0.56, -0.17],
            [1.18, 0.78, 0.21],
            [-0.29, 0., 0.],
            0x077f9c,
        );
        geo.block(
            [sign * 0.68, 0.73, -0.105],
            [1.07, 0.27, 0.2],
            [-0.29, 0., 0.],
            0x54e5e2,
        );
        geo.box3([sign * 1.87, -1.02, -1.78], [1.08, 1.55, 4.45], INK);
        for wheel in [-3.24, -1.82, -0.4] {
            geo.tube(
                [sign * 2.36, -1.08, wheel],
                [sign * 2.48, -1.08, wheel],
                0.57,
                0.51,
                6,
                STEEL,
            );
            geo.tube(
                [sign * 2.48, -1.08, wheel],
                [sign * 2.55, -1.08, wheel],
                0.31,
                0.,
                5,
                AMBER,
            );
        }
        geo.box3([sign * 1.94, -0.17, -1.42], [1.07, 0.76, 3.97], AMBER);
        panel(&mut geo, [sign * 1.94, -0.07, 0.58], 0.86, 0.41, INK);
        panel(&mut geo, [sign * 1.94, -0.07, 0.59], 0.63, 0.22, PAPER);
        geo.tube(
            [sign * 1.92, 0.04, -2.47],
            [sign * 1.92, 1.57, -2.47],
            0.19,
            0.19,
            5,
            INK,
        );
        geo.tube(
            [sign * 1.92, 1.41, -2.47],
            [sign * 1.92, 1.72, -2.47],
            0.25,
            0.22,
            5,
            STEEL,
        );
        geo.box3([sign * 1.17, 1.57, -0.62], [0.42, 0.29, 0.39], SIGNAL);
        panel(&mut geo, [sign * 1.17, 1.59, -0.41], 0.26, 0.11, GOLD);
        geo.tri(
            [sign * 0.7, 0.98, 0.02],
            [sign * 1.1, 0.98, 0.02],
            [sign * 1.27, 0.42, 0.11],
            FROST,
        );
        for tooth in 0..3 {
            let across = 0.46 + tooth as f32 * 0.7;
            let reach = 1.33 - across * 0.66 / BLADE;
            geo.tri(
                [sign * across, -0.48, reach],
                [sign * (across + 0.39), -0.48, reach - 0.09],
                [sign * (across + 0.16), -0.86, reach - 0.09],
                SNOW,
            );
        }
        let wing = sign * BLADE;
        for (base, top, near, far, color) in [
            (-1.83, -1.62, 1.53, 1.4, 0x8eb9d3),
            (-1.62, -0.83, 1.4, 1.17, 0xff6f0a),
            (-0.83, -0.58, 1.17, 1.23, GOLD),
            (-0.58, -0.45, 1.23, 1.3, INK),
        ] {
            geo.quad(
                [0., base, near],
                [wing, base, near - 0.66],
                [wing, top, far - 0.66],
                [0., top, far],
                color,
            );
        }
        for stripe in 0..4 {
            let left = stripe as f32 * 0.61 + 0.04;
            let corner = |width: f32, level: f32, reach: f32| {
                [sign * width, level, reach - width * 0.66 / BLADE + 0.015]
            };
            geo.quad(
                corner(left, -1.62, 1.4),
                corner(left + 0.32, -1.62, 1.4),
                corner(left + 0.61, -0.83, 1.17),
                corner(left + 0.29, -0.83, 1.17),
                INK,
            );
        }
        geo.block(
            [wing, -1.11, 0.37],
            [0.14, 1.49, 1.04],
            [-0.12, 0., 0.],
            GOLD,
        );
        geo.box3([wing, -0.01, 0.44], [0.085, 1.37, 0.085], INK);
        geo.box3([wing, 0.63, 0.44], [0.18, 0.33, 0.18], FIRE);
    }
    lens(&mut geo, 0.7);
    geo
}

fn powder() -> Geo {
    let mut geo = Geo::new();
    for sign in FLANKS {
        for chip in 1..=24 {
            let ratio = chip as f32 / 25.;
            let across = sign * (2.36 + ratio * 1.42);
            let level = -1.75 + ((chip * 17) % 23) as f32 * 0.063 * (0.5 + ratio);
            let depth = 0.91 - ratio * 3.;
            geo.tri(
                [across, level, depth],
                [across + sign * 0.3, level + 0.18, depth - 0.16],
                [across + sign * 0.07, level + 0.29, depth + 0.14],
                if chip % 3 == 0 { FROST } else { SNOW },
            );
        }
    }
    geo
}

fn gantry() -> Geo {
    let mut geo = Geo::new();
    geo.box3([3.94, 3.15, 0.], [1.38, 9.65, 2.18], 0x26304a);
    geo.box3([3.94, 0.46, 0.], [1.67, 2.68, 3.03], STEEL);
    geo.box3([3.94, 3.83, 0.], [1.54, 4.1, 2.32], 0xee4a26);
    panel(&mut geo, [3.91, 3.95, 1.17], 0.72, 2.91, INK);
    for index in 0..4 {
        panel(
            &mut geo,
            [3.91, 3.04 + index as f32 * 0.59, 1.18],
            0.52,
            0.25,
            GOLD,
        );
    }
    geo.block([2.43, 6.18, 0.], [0.59, 3.27, 1.58], [0., 0., 0.82], STEEL);
    geo.box3([0.97, 7.49, 0.], [7.62, 1.13, 2.18], 0xb12d33);
    geo.box3([0.97, 8.08, 0.], [7.69, 0.24, 2.22], FIRE);
    panel(&mut geo, [0.67, 7.5, 1.105], 6.44, 0.65, INK);
    for index in 0..5 {
        geo.block(
            [-1.83 + index as f32 * 1.24, 7.51, 1.13],
            [0.23, 1.11, 0.18],
            [0., 0., 0.76],
            FIRE,
        );
    }
    for flank in FLANKS {
        geo.box3([1.52 * flank, 6.64, 0.], [1.1, 1.91, 1.36], INK);
        geo.box3([1.52 * flank, 5.96, 0.], [1.26, 0.37, 1.56], AMBER);
    }
    paint(
        &mut geo,
        [0., 0.045, 0.],
        PRESS_WIDTH,
        PRESS_DEPTH,
        0x1d233d,
    );
    for sign in FLANKS {
        paint(&mut geo, [0., 0.05, 1.45 * sign], PRESS_WIDTH, 0.16, GOLD);
    }
    geo
}

fn ram(rod: f32) -> Geo {
    let mut geo = Geo::new();
    geo.box3([0., 0.79, 0.], [PRESS_WIDTH, 1.16, PRESS_DEPTH], 0xe83521);
    geo.box3([0., 0.14, 0.], [PRESS_WIDTH, 0.28, PRESS_DEPTH], INK);
    geo.box3([0., 1.32, 0.], [PRESS_WIDTH - 0.28, 0.32, 2.96], 0x861b41);
    for flank in FLANKS {
        geo.tube(
            [1.52 * flank, 1., 0.],
            [1.52 * flank, rod, 0.],
            0.44,
            0.44,
            6,
            0xbbd7e7,
        );
        geo.box3([1.52 * flank, 1.49, 0.], [1.31, 0.55, 1.83], STEEL);
        let depth = flank * (PRESS_DEPTH * 0.5 + 0.01);
        panel(&mut geo, [0., 0.69, depth], 6.21, 0.75, GOLD);
        hazard(&mut geo, [0., 0.69, depth + flank * 0.01], 10, 0.62, 0.75);
        panel(
            &mut geo,
            [0., 0.23, depth + flank * 0.03],
            6.33,
            0.14,
            SIGNAL,
        );
    }
    geo.box3([0., 0.82, 1.66], [1.26, 1.23, 0.21], INK);
    for sign in FLANKS {
        geo.quad(
            [0., 0.37, 1.79],
            [sign * 0.49, 0.83, 1.79],
            [sign * 0.49, 1.24, 1.79],
            [0., 0.79, 1.79],
            GOLD,
        );
    }
    geo
}

fn footprint() -> Geo {
    let mut geo = Geo::new();
    for index in 0..8 {
        paint(
            &mut geo,
            [0., 0.062, (index as f32 - 3.5) * 0.4],
            PRESS_WIDTH,
            0.26,
            SIGNAL,
        );
    }
    geo
}

fn interceptor() -> Geo {
    let mut geo = Geo::new();
    geo.tube([0., 0.2, -3.1], [0., 0., -0.1], 0.33, 1., 6, 0x472054);
    geo.tube([0., 0., -0.56], [0., 0., 0.11], 1.06, 0.89, 8, 0xf43239);
    geo.block([0., 0.69, -0.55], [1.41, 0.89, 1.36], [0.45, 0., 0.], INK);
    geo.block(
        [0., 0.82, -0.38],
        [1.23, 0.68, 1.34],
        [0.45, 0., 0.],
        0x30dbe9,
    );
    for sign in FLANKS {
        let hinge = [sign * 0.68, 0.27, -0.08];
        let shoulder = [sign * 1.47, 0.67, -0.46];
        let tip = [sign * 4.45, 0.64, -2.57];
        let keel = [sign * 1.12, -0.36, -2.46];
        let root = [sign * 0.31, 0., -1.4];
        geo.tri(hinge, shoulder, tip, 0xff4a2a);
        geo.tri(shoulder, keel, tip, 0x912344);
        geo.tri(hinge, tip, keel, 0xfa3226);
        geo.tri(root, shoulder, hinge, AMBER);
        geo.tri(root, keel, shoulder, 0x592450);
        geo.tri(root, hinge, keel, 0xdb1945);
        geo.block(
            [sign * 3.91, 0.94, -2.39],
            [0.21, 1.87, 0.87],
            [-0.42, 0., -sign * 0.51],
            SIGNAL,
        );
        geo.block(
            [sign * 3.58, 0.36, -2.05],
            [0.12, 0.34, 0.56],
            [-0.42, 0., -sign * 0.51],
            GOLD,
        );
        geo.tube(
            [sign * 2.35, 0.05, -2.94],
            [sign * 2.35, -0.19, -0.65],
            0.46,
            0.74,
            7,
            INK,
        );
        geo.tube(
            [sign * 2.35, -0.19, -0.68],
            [sign * 2.35, -0.21, -0.34],
            0.76,
            0.69,
            7,
            FIRE,
        );
        geo.tube(
            [sign * 2.35, -0.21, -0.35],
            [sign * 2.35, -0.21, -0.23],
            0.59,
            0.56,
            7,
            INK,
        );
        geo.tube(
            [sign * 2.35, -0.21, -0.23],
            [sign * 2.35, -0.21, -0.16],
            0.33,
            0.24,
            7,
            ICE,
        );
        geo.block(
            [sign * 0.96, -0.59, -0.43],
            [0.37, 0.24, 1.92],
            [-0.15, 0., sign * 0.35],
            0xab1552,
        );
        panel(&mut geo, [sign * 0.96, -0.46, 0.57], 0.28, 0.13, GOLD);
    }
    lens(&mut geo, 0.74);
    geo
}

fn reticle() -> Geo {
    let mut geo = Geo::new();
    for sign in FLANKS {
        paint(&mut geo, [sign * 3.3, 0.07, 0.], 0.09, 1., SIGNAL);
        for row in 0..14 {
            let depth = (row as f32 - 6.5) / 14.;
            paint(&mut geo, [sign * 3.1, 0.071, depth], 0.35, 0.042, SIGNAL);
            geo.quad(
                [-0.58, 0.072, depth + sign * 0.025],
                [0.03, 0.072, depth + sign * 0.025],
                [0.73, 0.072, depth],
                [0.14, 0.072, depth],
                0xff4829,
            );
        }
    }
    geo
}

fn curtain() -> Geo {
    let mut geo = Geo::new();
    paint(&mut geo, [0., 0.076, 0.], BEAM_WIDTH, 1., SIGNAL);
    paint(&mut geo, [0., 0.077, 0.], 0.66, 1., GOLD);
    paint(&mut geo, [0., 0.078, 0.], 0.24, 1., PAPER);
    for beam in 0..=10 {
        let depth = beam as f32 * 0.1 - 0.5;
        let width = if beam % 2 == 0 { 0.14 } else { 0.06 };
        geo.tri(
            [0., 1., 0.],
            [-width, 0., depth],
            [width, 0., depth],
            if beam % 2 == 0 { GOLD } else { FIRE },
        );
        geo.tri(
            [0., 1., 0.],
            [0., 0., depth - 0.009],
            [0., 0., depth + 0.009],
            SIGNAL,
        );
    }
    geo
}

enum Rig {
    Quarry {
        line: Mesh,
        spray: Mesh,
    },
    Carrier {
        frame: Mesh,
        head: [Mesh; 2],
        danger: Mesh,
        lock: Mesh,
        sweep: Mesh,
    },
}

pub(super) struct Art {
    floor: Mesh,
    unit: Mesh,
    gust: Mesh,
    rig: Rig,
}

impl Art {
    pub(super) unsafe fn new(stage: usize) -> Self {
        let mine = stage == 3;
        let rig = if mine {
            Rig::Quarry {
                line: Mesh::new(rail_line()),
                spray: Mesh::new(powder()),
            }
        } else {
            Rig::Carrier {
                frame: Mesh::new(gantry()),
                head: [Mesh::new(ram(5.95)), Mesh::new(ram(3.68))],
                danger: Mesh::new(footprint()),
                lock: Mesh::new(reticle()),
                sweep: Mesh::new(curtain()),
            }
        };
        Self {
            floor: Mesh::new(deck(mine)),
            unit: Mesh::new(if mine { plough() } else { interceptor() }),
            gust: Mesh::new(spindrift(mine)),
            rig,
        }
    }

    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        _motion: &Motion,
    ) {
        if game.boss.is_some() {
            return;
        }
        let eye = game.player.eye();
        let time = game.time;
        let travel = time * if game.stage == 3 { 19. } else { 28. };
        let flow = vec3(
            eye.x + time.sin() * 1.47,
            eye.y,
            eye.z + travel.rem_euclid(24.),
        );
        light.draw(
            &self.gust,
            view.clip * Mat4::from_translation(flow),
            0.,
            0.,
            Layer::Scene,
        );
        for floor in &game.platforms {
            if !convoy::cargo(floor.index)
                || !floor.active
                || (floor.center.z - eye.z).abs() > 58. + floor.depth * 0.5
                || !view.visible(floor.center, floor.depth * 0.56)
            {
                continue;
            }
            let model = Mat4::from_scale_rotation_translation(
                vec3(1., 1., floor.depth / 36.),
                Quat::IDENTITY,
                floor.center,
            );
            light.draw(&self.floor, view.clip * model, 0., 0., Layer::Scene);
            if let Rig::Carrier {
                frame,
                head,
                danger,
                ..
            } = &self.rig
            {
                for press in convoy::presses(game, *floor) {
                    if view.visible(press.pos + Vec3::Y * 3., 6.)
                        && (eye.z - press.pos.z).abs() < 44.
                    {
                        draw_press(
                            light,
                            view,
                            press,
                            frame,
                            &head[usize::from(press.clearance > 2.2)],
                            danger,
                        );
                    }
                }
            }
        }
        match &self.rig {
            Rig::Quarry { line, spray } => {
                let drift = time * 14.;
                let nearest = (eye.z - drift + TILE * 0.5).div_euclid(TILE) * TILE + drift;
                for segment in -1..=1 {
                    let depth = nearest + segment as f32 * TILE;
                    if !view.visible(vec3(0., 1., depth), 29.) {
                        continue;
                    }
                    light.draw(
                        line,
                        view.clip * Mat4::from_translation(Vec3::Z * depth),
                        0.,
                        0.,
                        Layer::Scene,
                    );
                }
                for blade in game.convoy.ploughs.iter().flatten() {
                    if !view.visible(blade.pos, 4.9) {
                        continue;
                    }
                    let node = game.drones.iter().find(|unit| unit.kind == blade.kind);
                    if node.is_none() && !blade.passed {
                        continue;
                    }
                    let flash = node.map_or(0., |unit| unit.flash * 0.56);
                    let bounce = (time * 21. + blade.kind as f32).sin() * 0.031;
                    let body = view.clip * Mat4::from_translation(blade.pos + Vec3::Y * bounce);
                    light.draw(&self.unit, body, 0., flash, Layer::Scene);
                    let spray_pos = body
                        * Mat4::from_translation(vec3(
                            0.,
                            (time * 29.).sin() * 0.13,
                            (time * 23.).cos() * 0.24,
                        ));
                    light.draw(spray, spray_pos, 0., 0., Layer::Scene);
                }
            }
            Rig::Carrier { lock, sweep, .. } => {
                let Some(craft) = game.convoy.patrol else {
                    return;
                };
                let Some(unit) = game.drones.iter().find(|unit| unit.kind == PATROL) else {
                    return;
                };
                let pose =
                    Mat4::from_rotation_translation(Quat::from_rotation_z(craft.bank), craft.pos);
                if view.visible(craft.pos, 4.8) {
                    light.draw(
                        &self.unit,
                        view.clip * pose,
                        0.,
                        unit.flash * 0.62,
                        Layer::Scene,
                    );
                }
                if craft.locked() {
                    draw_sweep(light, view, game, craft, lock, sweep);
                }
            }
        }
    }
}

unsafe fn draw_press(
    light: &mut Lighting,
    view: &View,
    press: Press,
    frame: &Mesh,
    head: &Mesh,
    danger: &Mesh,
) {
    let base =
        view.clip * Mat4::from_translation(press.pos) * Mat4::from_scale(vec3(press.side, 1., 1.));
    light.draw(frame, base, 0., 0., Layer::Scene);
    let warning = (press.phase * 28.).cos() * 0.2 + 0.21;
    if press.phase < 1. {
        light.draw(danger, base, 0., warning, Layer::Scene);
    }
    light.draw(
        head,
        base * Mat4::from_translation(Vec3::Y * press.clearance),
        0.,
        if press.phase < 1. { warning * 0.62 } else { 0. },
        Layer::Scene,
    );
}

unsafe fn draw_sweep(
    light: &mut Lighting,
    view: &View,
    game: &Game,
    craft: Patrol,
    lock: &Mesh,
    sweep: &Mesh,
) {
    let floor = game.platforms[usize::from(game.deck > 0)];
    let (mesh, model, flash) = if craft.firing() {
        let mut pose = Mat4::from_scale_rotation_translation(
            vec3(1., craft.pos.y - floor.center.y, floor.depth),
            Quat::IDENTITY,
            floor.center.with_x(craft.pos.x),
        );
        pose.y_axis.z = craft.pos.z - floor.center.z + 0.38;
        (sweep, pose, 0.08)
    } else {
        let pose = Mat4::from_scale_rotation_translation(
            vec3(craft.direction, 1., floor.depth),
            Quat::IDENTITY,
            floor.center + Vec3::X * craft.target,
        );
        (lock, pose, 0.2 + 0.19 * (game.time * 24.).sin())
    };
    light.draw(mesh, view.clip * model, 0., flash, Layer::Scene);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_convoy_geometry_stays_within_budget() {
        let quarry = spindrift(true).count()
            + 3 * (deck(true).count() + rail_line().count())
            + 2 * (plough().count() + powder().count());
        let carrier = spindrift(false).count()
            + 3 * deck(false).count()
            + 3 * (gantry().count()
                + ram(5.95).count().max(ram(3.68).count())
                + footprint().count())
            + interceptor().count()
            + reticle().count().max(curtain().count());
        assert!(quarry <= 3800, "quarry {quarry}");
        assert!(carrier <= 3800, "carrier {carrier}");
    }
}
