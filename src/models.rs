use crate::mesh::Geo;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

const INK: u32 = 0x101327;
const NIGHT: u32 = 0x252841;
const IRON: u32 = 0x424963;
const STEEL: u32 = 0x8395ad;
const SILVER: u32 = 0xc2d7db;
const IVORY: u32 = 0xfff2d7;
const WHITE: u32 = 0xfffcef;
const WINE: u32 = 0x721d37;
const RUBY: u32 = 0xbf2134;
const RED: u32 = 0xfa392a;
const FLAME: u32 = 0xff732d;
const GOLD: u32 = 0xffb82b;
const SUN: u32 = 0xffed55;
const AQUA: u32 = 0x19f6ed;
const MINT: u32 = 0xb5fff5;
const TEAL: u32 = 0x0c989f;
const BLUE: u32 = 0x28559a;
const INDIGO: u32 = 0x38306a;
const VIOLET: u32 = 0x8155da;
const PINK: u32 = 0xff4f9a;
const SIDES: [f32; 2] = [-1., 1.];

type Point = [f32; 3];

#[derive(Clone, Copy)]
struct Face {
    origin: Vec3,
    right: Vec3,
    up: Vec3,
}

const FRONT: Face = Face {
    origin: Vec3::ZERO,
    right: Vec3::X,
    up: Vec3::Y,
};

fn shadow(color: u32) -> u32 {
    ((color & 0xfefefe) >> 1) + ((color & 0xfcfcfc) >> 2)
}

impl Face {
    fn offset(self, delta: Point) -> Self {
        Self {
            origin: self.point(delta),
            ..self
        }
    }

    fn mirror(self, sign: f32) -> Self {
        Self {
            right: self.right * sign,
            ..self
        }
    }

    fn spin(self, angle: f32) -> Self {
        let (sine, cosine) = angle.sin_cos();
        Self {
            right: cosine * self.right + sine * self.up,
            up: cosine * self.up - sine * self.right,
            ..self
        }
    }

    fn point(self, [across, height, depth]: Point) -> Vec3 {
        self.origin + self.right * across + self.up * height + Vec3::Z * depth
    }

    fn rod(self, geo: &mut Geo, from: Point, to: Point, radii: [f32; 2], sides: usize, color: u32) {
        geo.tube(
            self.point(from).into(),
            self.point(to).into(),
            radii[0],
            radii[1],
            sides,
            color,
        );
    }

    fn bar(self, geo: &mut Geo, at: Point, size: Point, angle: f32, color: u32) {
        let axis = self.spin(angle).right;
        geo.block(
            self.point(at).into(),
            size,
            [0., 0., axis.y.atan2(axis.x)],
            color,
        );
    }

    fn disc(self, geo: &mut Geo, at: Point, radius: f32, depth: f32, sides: usize, color: u32) {
        let front = self.point(at);
        geo.tube(
            (front - depth * Vec3::Z).into(),
            front.into(),
            radius,
            radius,
            sides,
            color,
        );
    }

    fn decal(self, geo: &mut Geo, width: f32, height: f32, color: u32) {
        let corner = |across, rise| self.point([across * width, rise * height, 0.]).into();
        applique(
            geo,
            &[
                corner(-0.5, -0.5),
                corner(0.5, -0.5),
                corner(0.5, 0.5),
                corner(-0.5, 0.5),
            ],
            color,
        );
    }

    fn plate(self, geo: &mut Geo, outline: &[[f32; 2]], [front, depth]: [f32; 2], color: u32) {
        let count = outline.len();
        let corner = |index: usize| {
            let [across, height] = outline[index % count];
            self.point([across, height, front])
        };
        let center = (0..count).map(corner).sum::<Vec3>() / count as f32;
        let invert = (corner(0) - center).cross(corner(1) - center).z < 0.;
        let edge = |index| {
            if invert {
                corner(count - index)
            } else {
                corner(index)
            }
        };
        let rim = |index| edge(index) - Vec3::Z * (depth * 0.29).min(0.12);
        let cap = |index| edge(index).lerp(center, 0.16).to_array();
        let back = |index| (edge(index) - Vec3::Z * depth).to_array();
        for index in 0..count {
            let next = index + 1;
            geo.quad(
                back(index),
                back(next),
                rim(next).into(),
                rim(index).into(),
                shadow(shadow(color)),
            );
            geo.quad(
                rim(index).into(),
                rim(next).into(),
                cap(next),
                cap(index),
                shadow(color),
            );
            if index > 0 && next < count {
                geo.tri(cap(0), cap(index), cap(next), color);
                geo.tri(back(0), back(next), back(index), shadow(color));
            }
        }
    }

    fn blade(self, geo: &mut Geo, root: Point, elbow: Point, tip: Point, ridge: Point, color: u32) {
        let [root, elbow, tip, ridge] = [root, elbow, tip, ridge].map(|point| self.point(point));
        let (root, elbow) = if (elbow - root).cross(tip - root).dot(ridge - root) > 0. {
            (root, elbow)
        } else {
            (elbow, root)
        };
        geo.tri(root.into(), elbow.into(), ridge.into(), color);
        geo.tri(elbow.into(), tip.into(), ridge.into(), color);
        geo.tri(tip.into(), root.into(), ridge.into(), shadow(color));
        geo.tri(root.into(), tip.into(), elbow.into(), shadow(shadow(color)));
    }

    fn lathe(self, geo: &mut Geo, sides: usize, start: [f32; 2], bands: &[(f32, f32, u32)]) {
        let spoke = |index: usize| {
            let (sine, cosine) = (TAU * (index % sides) as f32 / sides as f32).sin_cos();
            Vec3::new(cosine, sine, 0.)
        };
        for index in 0..sides {
            let left = spoke(index);
            let right = spoke(index + 1);
            let [mut radius, mut depth] = start;
            let vertex = |axis: Vec3, radius: f32, depth: f32| {
                (self.origin + axis * radius + Vec3::Z * depth).to_array()
            };
            for &(outer, end, color) in bands {
                let first = vertex(left, radius, depth);
                let second = vertex(right, radius, depth);
                let third = vertex(right, outer, end);
                let last = vertex(left, outer, end);
                if radius > 0. {
                    geo.tri(first, second, last, color);
                }
                if outer > 0. {
                    geo.tri(second, third, last, color);
                }
                radius = outer;
                depth = end;
            }
        }
    }
}

fn reactor(geo: &mut Geo) {
    FRONT.lathe(
        geo,
        16,
        [0., -1.18],
        &[
            (0.84, -1.04, NIGHT),
            (0.92, -0.32, INK),
            (0.83, -0.14, STEEL),
            (0.72, -0.14, SILVER),
            (0.65, -0.21, IRON),
            (0.56, -0.2, INK),
            (0.53, -0.08, RUBY),
            (0.46, 0., FLAME),
            (0.32, 0.10, GOLD),
            (0.2, 0.15, SUN),
            (0., 0.17, WHITE),
        ],
    );
    for index in 0..4 {
        let lug = FRONT.spin(index as f32 * PI * 0.5);
        lug.bar(geo, [0., 0.8, -0.16], [0.32, 0.27, 0.16], 0., NIGHT);
        lug.bar(geo, [0., 0.78, -0.064], [0.18, 0.095, 0.05], 0., AQUA);
    }
}

pub fn boss(stage: usize) -> Geo {
    let mut geo = Geo::new();
    match stage {
        0 => centipede(&mut geo),
        1 => leviathan(&mut geo),
        2 => warden(&mut geo),
        3 => burrower(&mut geo),
        4 => twins(&mut geo),
        5 => titan(&mut geo),
        6 => carrier(&mut geo),
        _ => planet(&mut geo),
    }
    reactor(&mut geo);
    geo
}

fn centipede(geo: &mut Geo) {
    geo.ell([0., 0.04, -1.52], [2.03, 1.63, 1.06], 12, 6, WINE);
    FRONT.plate(
        geo,
        &[
            [-1.92, 0.98],
            [0., 1.79],
            [1.92, 0.98],
            [1.62, -0.2],
            [0., -1.38],
            [-1.62, -0.2],
        ],
        [-0.56, 1.04],
        INK,
    );
    FRONT.plate(
        geo,
        &[
            [-1.94, 0.8],
            [-1.55, 1.37],
            [0., 1.81],
            [1.55, 1.37],
            [1.94, 0.8],
            [0., 0.55],
        ],
        [-0.4, 1.16],
        RED,
    );
    FRONT.plate(
        geo,
        &[[-1.06, -0.66], [0., -1.59], [1.06, -0.66]],
        [-0.42, 0.68],
        STEEL,
    );
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.plate(
            geo,
            &[[0.87, 1.05], [2.12, 1.92], [1.84, 0.75], [1.39, 0.55]],
            [-0.31, 0.83],
            RED,
        );
        side.blade(
            geo,
            [1.13, 1.19, -0.24],
            [1.46, 1.12, -0.2],
            [2.1, 1.9, -0.4],
            [1.69, 1.45, -0.21],
            FLAME,
        );
        side.plate(
            geo,
            &[[0.76, 0.41], [1.91, 0.95], [1.69, 0.04], [0.8, -0.16]],
            [-0.33, 0.62],
            NIGHT,
        );
        side.plate(
            geo,
            &[[0.9, 0.24], [1.74, 0.66], [1.45, 0.2], [0.82, 0.01]],
            [-0.21, 0.14],
            SUN,
        );
        side.blade(
            geo,
            [0.77, 0.42, -0.14],
            [1.23, 0.42, -0.16],
            [1.95, 0.98, -0.18],
            [1.44, 0.71, -0.26],
            IVORY,
        );
        side.plate(
            geo,
            &[[0.73, -0.68], [1.89, 0.04], [1.55, -0.66], [0.68, -1.12]],
            [-0.34, 0.91],
            RUBY,
        );
        side.bar(geo, [0.48, 1.36, -0.37], [0.63, 0.12, 0.1], -0.21, GOLD);
        for index in 0..3 {
            let step = index as f32;
            side.bar(
                geo,
                [0.76 + 0.2 * step, 0.98 - 0.046 * step, -0.38],
                [0.09, 0.29, 0.07],
                0.68,
                WINE,
            );
            side.bar(
                geo,
                [0.1 + step * 0.16, -1.15 + 0.1 * step, -0.42],
                [0.088, 0.41, 0.08],
                0.,
                INK,
            );
        }
        side.rod(
            geo,
            [1.33, 0.19, -1.52],
            [2.6, 0.75, -0.92],
            [0.42, 0.29],
            7,
            IRON,
        );
        side.rod(
            geo,
            [1.48, -0.02, -1.23],
            [2.49, 0.5, -0.74],
            [0.132, 0.107],
            6,
            STEEL,
        );
        side.disc(geo, [2.64, 0.74, -0.5], 0.23, 0.64, 8, INK);
        side.disc(geo, [2.64, 0.74, -0.46], 0.153, 0.09, 8, IRON);
        side.disc(geo, [2.64, 0.74, -0.437], 0.083, 0.09, 6, GOLD);
        side.plate(
            geo,
            &[[1.42, -0.07], [2.09, 0.42], [2.04, -0.14], [1.33, -0.75]],
            [-0.43, 0.68],
            RED,
        );
        side.bar(
            geo,
            [1.689, -0.217, -0.409],
            [0.462, 0.095, 0.117],
            0.607,
            FLAME,
        );
        side.plate(
            geo,
            &[[0.04, 1.569], [0.56, 1.406], [0.569, 1.89], [0.157, 2.055]],
            [-1.09, 0.78],
            IRON,
        );
        side.bar(
            geo,
            [0.313, 1.806, -1.065],
            [0.361, 0.083, 0.11],
            -0.156,
            NIGHT,
        );
        side.bar(
            geo,
            [0.33, 1.682, -1.065],
            [0.365, 0.068, 0.104],
            -0.156,
            RUBY,
        );
        side.plate(
            geo,
            &[
                [1.48, 0.62],
                [2.51, 1.12],
                [2.97, 0.86],
                [2.34, 0.41],
                [1.86, 0.14],
            ],
            [-0.57, 0.83],
            RED,
        );
        side.bar(geo, [2.28, 0.91, -0.57], [0.63, 0.09, 0.12], 0.43, FLAME);
        side.blade(
            geo,
            [2.43, 0.65, -1.2],
            [2.93, 0.89, -0.83],
            [3.68, -0.98, -0.14],
            [3.03, 0.04, -0.37],
            IRON,
        );
        side.blade(
            geo,
            [2.68, 0.78, -0.57],
            [3.03, 0.68, -0.51],
            [3.56, -0.81, -0.17],
            [3.1, 0.08, -0.3],
            RUBY,
        );
        side.rod(
            geo,
            [1.28, -0.72, -1.39],
            [2.1, -0.91, -0.24],
            [0.45, 0.34],
            7,
            INK,
        );
        side.plate(
            geo,
            &[
                [1.23, -0.94],
                [2.14, -0.53],
                [2.58, -0.91],
                [2.21, -1.28],
                [1.48, -1.32],
            ],
            [-0.04, 0.72],
            RUBY,
        );
        side.disc(geo, [2.13, -0.91, 0.02], 0.25, 0.14, 8, INK);
        side.disc(geo, [2.13, -0.91, 0.07], 0.14, 0.09, 6, STEEL);
        side.plate(
            geo,
            &[
                [1.85, -0.979],
                [2.1, -1.066],
                [1.865, -1.651],
                [1.662, -1.409],
            ],
            [-0.024, 0.54],
            IRON,
        );
        side.blade(
            geo,
            [2.11, -1.22, -0.34],
            [2.26, -1.28, -0.16],
            [2.01, -1.85, 0.31],
            [2.04, -1.4, 0.11],
            IVORY,
        );
        side.blade(
            geo,
            [2.13, -1.18, -0.62],
            [2.56, -0.9, -0.2],
            [2.31, -2.08, 0.32],
            [2.46, -1.36, 0.19],
            SILVER,
        );
        side.plate(
            geo,
            &[
                [0.78, -1.05],
                [1.75, -0.79],
                [1.59, -1.49],
                [1.04, -1.93],
                [0.87, -1.37],
            ],
            [0.11, 0.6],
            INK,
        );
        side.blade(
            geo,
            [1.23, -1.1, -0.18],
            [1.67, -1.04, 0.1],
            [0.86, -2.27, 0.56],
            [1.46, -1.53, 0.38],
            IVORY,
        );
    }
}

fn leviathan(geo: &mut Geo) {
    geo.ell([0., 0.13, -1.56], [2.2, 1.65, 1.2], 16, 8, BLUE);
    geo.ell([0., -0.34, -0.95], [1.93, 1.36, 0.71], 16, 6, TEAL);
    geo.ell([0., -0.26, -0.72], [1.63, 1.22, 0.46], 16, 6, INK);
    FRONT.plate(
        geo,
        &[[-1.18, 0.9], [0., 1.82], [1.18, 0.9], [0., 0.57]],
        [-0.37, 0.95],
        0x2887b9,
    );
    FRONT.rod(
        geo,
        [0., 1.25, -1.47],
        [0., 2.5, -1.02],
        [0.22, 0.12],
        8,
        INDIGO,
    );
    FRONT.rod(
        geo,
        [0., 2.47, -1.08],
        [0., 2.72, -0.14],
        [0.15, 0.12],
        8,
        TEAL,
    );
    FRONT.rod(
        geo,
        [0., 2.72, -0.21],
        [0., 2.12, 0.27],
        [0.12, 0.08],
        8,
        INDIGO,
    );
    geo.ell([0., 2.1, 0.29], [0.25, 0.32, 0.26], 8, 5, AQUA);
    FRONT.disc(geo, [0., 2.12, 0.54], 0.13, 0.11, 8, MINT);
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.blade(
            geo,
            [0.38, 1.21, -1.1],
            [1.55, 0.7, -2.07],
            [2.31, 2.12, -1.81],
            [1.36, 1.45, -0.9],
            TEAL,
        );
        side.plate(
            geo,
            &[[0.01, 1.67], [0.87, 1.13], [0.52, 1.114], [0.044, 1.39]],
            [-0.332, 0.21],
            TEAL,
        );
        for index in 0..3 {
            let step = index as f32;
            side.disc(
                geo,
                [0.153 + step * 0.206, 1.336 - step * 0.106, -0.276],
                0.066 - step * 0.009,
                0.14,
                6,
                AQUA,
            );
        }
        side.plate(
            geo,
            &[
                [0.365, -1.598],
                [1.616, -1.071],
                [1.524, -1.329],
                [0.492, -1.737],
            ],
            [-0.107, 0.28],
            TEAL,
        );
        side.bar(
            geo,
            [0.951, -1.395, -0.105],
            [0.786, 0.088, 0.09],
            0.397,
            AQUA,
        );
        for index in 0..3 {
            let fin = side.spin(-0.46 * index as f32);
            let span = 3.86 - index as f32 * 0.49;
            fin.blade(
                geo,
                [1.36, 0.31, -1.1],
                [2.32, 0.22, -1.77],
                [span, 1.65, -2.24],
                [2.56, 1.11, -0.98],
                BLUE,
            );
            fin.blade(
                geo,
                [1.71, 0.74, -0.83],
                [2.59, 1.14, -0.94],
                [span, 1.65, -2.19],
                [2.65, 1.34, -0.93],
                AQUA,
            );
            fin.plate(
                geo,
                &[[1.45, 0.67], [2.65, 1.19], [2.03, 0.46], [1.55, 0.24]],
                [-0.58, 0.72],
                0x2686b0,
            );
            fin.bar(geo, [2.08, 0.83, -0.54], [0.53, 0.077, 0.12], 0.49, MINT);
        }
        side.plate(
            geo,
            &[[0.58, 0.79], [1.68, 1.43], [1.98, 0.37], [1.28, 0.19]],
            [-0.39, 0.96],
            NIGHT,
        );
        side.plate(
            geo,
            &[[0.81, 0.96], [1.93, 1.53], [1.68, 0.87], [1.26, 0.6]],
            [-0.24, 0.38],
            TEAL,
        );
        side.plate(
            geo,
            &[[0.85, 0.71], [1.78, 1.07], [1.53, 0.5], [1.2, 0.43]],
            [-0.17, 0.22],
            AQUA,
        );
        side.bar(geo, [1.4, 0.73, -0.16], [0.11, 0.46, 0.09], -0.12, INK);
        side.plate(
            geo,
            &[
                [0., -1.34],
                [0.89, -0.97],
                [1.88, -0.62],
                [1.65, -1.29],
                [0.43, -1.86],
            ],
            [-0.21, 0.8],
            0x2c74a4,
        );
        side.plate(
            geo,
            &[[0.81, 0.07], [1.63, 0.36], [1.66, -0.37], [0.58, -1.074]],
            [-0.224, 0.48],
            NIGHT,
        );
        for index in 0..3 {
            let step = index as f32;
            let across = 0.72 + step * 0.321;
            let height = -1.163 + step * 0.191;
            side.rod(
                geo,
                [across, height, -0.076],
                [across - 0.04, height + 0.397, 0.158],
                [0.136, 0.],
                5,
                IVORY,
            );
        }
        side.rod(
            geo,
            [1.47, 0.266, -0.105],
            [1.22, -0.404, 0.279],
            [0.188, 0.],
            6,
            WHITE,
        );
        side.rod(
            geo,
            [1.73, -0.4, -0.69],
            [2.59, -1.29, 0.02],
            [0.17, 0.1],
            6,
            TEAL,
        );
        side.rod(
            geo,
            [2.59, -1.29, 0.02],
            [3.15, -1.97, -0.33],
            [0.106, 0.056],
            6,
            AQUA,
        );
        side.blade(
            geo,
            [2.97, -1.8, -0.19],
            [3.34, -1.95, -0.45],
            [3.54, -2.36, -0.85],
            [3.18, -2.06, -0.22],
            MINT,
        );
    }
}

fn warden(geo: &mut Geo) {
    FRONT.lathe(
        geo,
        24,
        [1.82, -1.31],
        &[
            (2.28, -1.31, INDIGO),
            (2.43, -1.11, IRON),
            (2.43, -0.63, INDIGO),
            (2.28, -0.44, SILVER),
            (1.86, -0.44, NIGHT),
            (1.75, -0.62, VIOLET),
            (1.75, -0.85, AQUA),
            (1.82, -1.31, INDIGO),
        ],
    );
    FRONT.plate(
        geo,
        &[[0., 1.44], [1.39, 0.], [0., -1.44], [-1.39, 0.]],
        [-0.39, 0.79],
        INDIGO,
    );
    for index in 0..8 {
        let arm = FRONT.spin(index as f32 * PI / 4.);
        if index % 2 == 0 {
            arm.bar(geo, [0., 1.5, -0.78], [0.32, 1.28, 0.43], 0., IRON);
            arm.bar(geo, [0., 1.57, -0.52], [0.077, 0.83, 0.14], 0., GOLD);
            arm.plate(
                geo,
                &[[-0.46, 2.32], [0., 2.94], [0.46, 2.32], [0., 1.63]],
                [-0.23, 0.96],
                IVORY,
            );
            arm.plate(
                geo,
                &[[-0.26, 2.27], [0., 2.69], [0.26, 2.27], [0., 1.86]],
                [-0.16, 0.19],
                INDIGO,
            );
            arm.disc(geo, [0., 2.27, -0.09], 0.16, 0.14, 8, AQUA);
            arm.plate(
                geo,
                &[[-0.24, 0.94], [0., 1.39], [0.24, 0.94], [0., 0.76]],
                [-0.23, 0.42],
                GOLD,
            );
        } else {
            arm.plate(
                geo,
                &[
                    [-0.92, 2.12],
                    [0., 2.43],
                    [0.92, 2.12],
                    [0.54, 1.81],
                    [-0.54, 1.81],
                ],
                [-0.28, 0.84],
                IVORY,
            );
            arm.bar(geo, [0., 2.06, -0.26], [0.82, 0.2, 0.09], 0., INDIGO);
            for notch in -1..=1 {
                arm.bar(
                    geo,
                    [0.23 * notch as f32, 2.06, -0.2],
                    [0.13, 0.115, 0.06],
                    0.18,
                    AQUA,
                );
            }
            arm.blade(
                geo,
                [-0.32, 2.23, -0.8],
                [0.33, 2.34, -0.81],
                [0.57, 3.29, -1.24],
                [0., 2.65, -0.34],
                GOLD,
            );
        }
        arm.bar(geo, [0.79, 1.92, -0.41], [0.105, 0.43, 0.12], -0.39, VIOLET);
        arm.bar(
            geo,
            [0.812, 1.962, -0.374],
            [0.044, 0.216, 0.138],
            -0.39,
            MINT,
        );
        arm.blade(
            geo,
            [0.146, 1.02, -0.38],
            [0.446, 0.699, -0.57],
            [0.9, 1.18, -0.697],
            [0.444, 0.97, -0.22],
            VIOLET,
        );
    }
}

fn burrower(geo: &mut Geo) {
    const BRASS: u32 = 0xdf7e28;
    FRONT.lathe(
        geo,
        18,
        [0., -2.48],
        &[
            (1.52, -2.07, IRON),
            (2.01, -1.38, BRASS),
            (2.22, -0.64, WINE),
            (1.94, -0.43, FLAME),
            (1.54, -0.51, NIGHT),
            (1.37, -0.79, RUBY),
            (0.8, -0.97, INK),
        ],
    );
    for index in 0..6 {
        let jaw = FRONT.spin(index as f32 * TAU / 6.);
        jaw.plate(
            geo,
            &[
                [-1.06, 1.95],
                [-0.39, 2.62],
                [0.57, 2.41],
                [0.8, 1.75],
                [0., 1.55],
            ],
            [-0.19, 1.08],
            BRASS,
        );
        jaw.plate(
            geo,
            &[[-1.11, 1.98], [-0.5, 2.68], [0.38, 2.48], [-0.22, 2.16]],
            [-0.08, 0.48],
            GOLD,
        );
        jaw.plate(
            geo,
            &[[-0.94, 1.79], [-0.51, 2.14], [0.58, 1.95], [0.37, 1.63]],
            [-0.06, 0.38],
            NIGHT,
        );
        jaw.bar(
            geo,
            [-0.18, 1.88, -0.03],
            [0.76, 0.112, 0.089],
            -0.15,
            FLAME,
        );
        jaw.blade(
            geo,
            [-0.7, 2.08, -0.66],
            [-0.75, 1.67, -0.15],
            [-1.82, 2.28, -0.76],
            [-1.3, 2.31, -0.43],
            STEEL,
        );
        jaw.disc(geo, [0.53, 2.1, -0.08], 0.16, 0.19, 6, IRON);
        jaw.disc(geo, [0.53, 2.1, -0.035], 0.095, 0.16, 6, SILVER);
        jaw.bar(
            geo,
            [-0.517, 2.331, -0.044],
            [0.421, 0.083, 0.12],
            0.808,
            IRON,
        );
        jaw.bar(
            geo,
            [-0.251, 2.375, -0.044],
            [0.271, 0.075, 0.12],
            0.808,
            IRON,
        );
        jaw.rod(
            geo,
            [0.48, 1.61, -0.47],
            [-0.19, 0.94, 0.41],
            [0.35, 0.],
            5,
            IVORY,
        );
        jaw.rod(
            geo,
            [-0.12, 1.55, -0.34],
            [-0.54, 1.03, 0.21],
            [0.22, 0.],
            5,
            SILVER,
        );
        jaw.rod(
            geo,
            [-0.52, 1.52, -0.33],
            [-0.84, 1.04, 0.13],
            [0.17, 0.],
            5,
            IVORY,
        );
        jaw.plate(
            geo,
            &[[-0.02, 1.92], [0.6, 1.94], [0.73, 1.54], [0.14, 1.28]],
            [0.06, 0.36],
            RUBY,
        );
        jaw.blade(
            geo,
            [0.3, 1.69, 0.13],
            [0.64, 1.61, 0.03],
            [-0.08, 0.93, 0.49],
            [0.2, 1.27, 0.36],
            WHITE,
        );
    }
}

fn twins(geo: &mut Geo) {
    geo.ell([0., 0., -1.03], [1.13, 1.12, 0.62], 10, 5, INDIGO);
    for sign in SIDES {
        let (shell, light, trim) = if sign < 0. {
            (BLUE, AQUA, MINT)
        } else {
            (0xa23490, PINK, 0xffcce9)
        };
        let side = FRONT.spin(0.24).mirror(sign);
        side.rod(
            geo,
            [0.5, 0., -0.86],
            [2., 0., -1.13],
            [0.51, 0.34],
            8,
            NIGHT,
        );
        side.plate(
            geo,
            &[[0.05, 0.95], [0.38, 1.23], [1.61, 0.27], [1.18, 0.11]],
            [-0.52, 0.62],
            light,
        );
        side.plate(
            geo,
            &[[0.05, -0.95], [0.38, -1.23], [1.61, -0.27], [1.18, -0.11]],
            [-0.52, 0.62],
            light,
        );
        let twin = side.offset([1.97, 0., -0.15]).spin(-0.24 * sign);
        geo.ell(
            twin.point([0., 0., -1.02]).into(),
            [0.98, 1.24, 0.93],
            12,
            6,
            shell,
        );
        twin.plate(
            geo,
            &[
                [-0.91, 0.16],
                [-0.44, 0.78],
                [0.95, 0.38],
                [0.52, -0.77],
                [-0.23, -1.06],
            ],
            [-0.05, 1.1],
            NIGHT,
        );
        twin.plate(
            geo,
            &[
                [-0.93, 0.45],
                [-0.41, 1.17],
                [0.3, 1.28],
                [0.95, 0.57],
                [0.29, 0.31],
                [-0.59, 0.08],
            ],
            [0.08, 0.71],
            IVORY,
        );
        twin.plate(
            geo,
            &[[-0.87, 0.47], [-0.43, 1.16], [-0.02, 1.26], [-0.32, 0.4]],
            [0.13, 0.2],
            shell,
        );
        twin.plate(
            geo,
            &[[-0.71, -0.01], [0.62, 0.41], [0.12, -0.19], [-0.44, -0.28]],
            [0.05, 0.31],
            light,
        );
        twin.plate(
            geo,
            &[[-0.58, -0.09], [0.42, 0.24], [-0.31, -0.17]],
            [0.089, 0.08],
            trim,
        );
        twin.plate(
            geo,
            &[
                [0.52, 0.08],
                [0.98, 0.51],
                [0.71, -0.76],
                [-0.19, -1.29],
                [-0.02, -0.69],
            ],
            [0.18, 0.79],
            IVORY,
        );
        twin.blade(
            geo,
            [-0.31, -0.76, -0.16],
            [0.41, -0.71, 0.27],
            [-0.42, -1.31, -0.06],
            [0.03, -0.42, 0.12],
            shell,
        );
        twin.disc(geo, [0.9, 0.03, 0.23], 0.4, 0.81, 8, shell);
        twin.disc(geo, [0.9, 0.03, 0.28], 0.29, 0.16, 8, NIGHT);
        twin.disc(geo, [0.9, 0.03, 0.33], 0.2, 0.2, 6, light);
        twin.plate(
            geo,
            &[
                [0.409, -0.118],
                [0.761, -0.251],
                [0.555, -0.671],
                [0.06, -0.857],
            ],
            [0.219, 0.311],
            shell,
        );
        twin.bar(
            geo,
            [0.448, -0.53, 0.223],
            [0.397, 0.094, 0.089],
            0.395,
            light,
        );
        twin.bar(
            geo,
            [0.146, 0.792, 0.088],
            [0.29, 0.118, 0.085],
            -0.407,
            shell,
        );
        twin.bar(
            geo,
            [0.377, 0.687, 0.088],
            [0.112, 0.118, 0.085],
            -0.407,
            shell,
        );
        for direction in SIDES {
            let horn = twin.spin(PI * (1. - direction) * 0.5).mirror(direction);
            horn.plate(
                geo,
                &[
                    [-0.34, 0.92],
                    [0.24, 1.83],
                    [1.14, 1.41],
                    [1.32, 0.89],
                    [0.61, 0.65],
                ],
                [-0.64, 0.67],
                shell,
            );
            horn.blade(
                geo,
                [0.83, 0.99, -0.73],
                [-0.11, 1.39, -0.71],
                [-1.67, 2.09, -0.62],
                [-0.21, 1.98, -0.48],
                light,
            );
            horn.blade(
                geo,
                [0.62, 0.28, -0.16],
                [1.21, 0.19, -0.42],
                [1.82, 1.6, -0.41],
                [1.14, 0.9, -0.06],
                shell,
            );
            horn.blade(
                geo,
                [0.81, 0.44, -0.02],
                [1.18, 0.62, -0.12],
                [1.71, 1.48, -0.27],
                [1.12, 0.94, -0.08],
                trim,
            );
            horn.bar(
                geo,
                [-1.49, 1.56, -0.51],
                [0.29, 0.29, 0.34],
                PI * 0.25,
                light,
            );
        }
    }
}

fn titan(geo: &mut Geo) {
    const OXIDE: u32 = 0x9c3528;
    geo.ell([0., -0.23, -1.51], [2.05, 1.66, 1.17], 12, 6, OXIDE);
    FRONT.plate(
        geo,
        &[
            [-1.78, 0.69],
            [1.78, 0.69],
            [1.19, -1.39],
            [0., -1.89],
            [-1.19, -1.39],
        ],
        [-0.61, 1.37],
        NIGHT,
    );
    FRONT.plate(
        geo,
        &[
            [-0.83, 1.65],
            [0., 2.14],
            [0.83, 1.65],
            [0.62, 0.92],
            [0., 0.66],
            [-0.62, 0.92],
        ],
        [-0.54, 1.11],
        OXIDE,
    );
    FRONT.plate(
        geo,
        &[[-0.76, 1.6], [0.76, 1.6], [0.41, 1.03], [-0.41, 1.03]],
        [-0.46, 0.21],
        INK,
    );
    FRONT.plate(
        geo,
        &[[-0.62, 1.51], [0.62, 1.51], [0.31, 1.21], [-0.31, 1.21]],
        [-0.4, 0.21],
        FLAME,
    );
    FRONT.disc(geo, [0., 1.38, -0.34], 0.134, 0.18, 8, SUN);
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.bar(geo, [0.49, 1.66, -0.39], [0.99, 0.23, 0.48], 0.24, IRON);
        side.blade(
            geo,
            [0.58, 1.56, -0.51],
            [0.83, 1.27, -0.74],
            [1.29, 2.24, -1.15],
            [0.84, 1.81, -0.47],
            GOLD,
        );
        for index in 0..2 {
            let chimney = side
                .offset([
                    1.51 + index as f32 * 0.77,
                    2.46 - index as f32 * 0.39,
                    -1.56,
                ])
                .spin(-0.1 - index as f32 * 0.13);
            chimney.rod(geo, [0., -1.65, 0.], [0., 0., 0.], [0.43, 0.24], 8, NIGHT);
            for height in [-0.54, -0.23] {
                chimney.rod(
                    geo,
                    [0., height, 0.],
                    [0., height + 0.13, 0.],
                    [0.32, 0.32],
                    8,
                    FLAME,
                );
            }
            chimney.rod(geo, [0., -0.14, 0.], [0., 0.1, 0.], [0.37, 0.39], 8, IRON);
            chimney.blade(
                geo,
                [-0.25, 0.06, 0.],
                [0.21, 0.07, 0.],
                [0.14, 0.56, 0.04],
                [0., 0.17, 0.15],
                FLAME,
            );
        }
        side.plate(
            geo,
            &[
                [0.76, 0.78],
                [1.61, 1.45],
                [2.76, 1.12],
                [3.2, 0.25],
                [2.16, -0.14],
                [1.11, 0.13],
            ],
            [-0.46, 1.8],
            OXIDE,
        );
        side.plate(
            geo,
            &[
                [1.16, 1.21],
                [1.52, 1.61],
                [2.82, 1.28],
                [3.2, 0.55],
                [2.53, 0.73],
            ],
            [-0.29, 1.45],
            IRON,
        );
        side.bar(geo, [2.25, 1.25, -0.29], [1.19, 0.115, 0.12], -0.25, FLAME);
        side.disc(geo, [2.146, 0.55, -0.39], 0.414, 0.46, 8, INK);
        side.disc(geo, [2.146, 0.55, -0.362], 0.295, 0.096, 8, OXIDE);
        side.disc(geo, [2.146, 0.55, -0.314], 0.175, 0.089, 8, FLAME);
        side.bar(
            geo,
            [2.141, 0.546, -0.296],
            [0.692, 0.091, 0.137],
            0.15,
            IRON,
        );
        side.plate(
            geo,
            &[[0.8, 0.39], [1.9, 0.65], [1.33, -0.69], [0.91, -0.95]],
            [-0.32, 0.58],
            IRON,
        );
        for index in 0..3 {
            let step = index as f32;
            side.bar(
                geo,
                [1.25 + step * 0.16, 0.26 + step * 0.033, -0.3],
                [0.096, 0.36, 0.13],
                -0.43,
                GOLD,
            );
            side.bar(
                geo,
                [0.62, -0.97 - step * 0.21, -0.58],
                [1.2 - step * 0.22, 0.091, 0.16],
                0.35,
                FLAME,
            );
        }
        side.rod(
            geo,
            [2.44, 0.33, -1.36],
            [2.62, -0.82, -0.29],
            [0.61, 0.43],
            8,
            INK,
        );
        let fist = side.offset([2.64, -1.02, 0.04]).spin(-0.21);
        fist.plate(
            geo,
            &[
                [-0.88, 0.45],
                [-0.51, 1.05],
                [0.61, 1.05],
                [0.95, 0.5],
                [0.8, -0.64],
                [-0.68, -0.64],
            ],
            [0.23, 1.21],
            NIGHT,
        );
        fist.plate(
            geo,
            &[[-0.85, 0.77], [-0.53, 1.17], [0.72, 1.17], [0.93, 0.73]],
            [0.38, 1.08],
            RED,
        );
        fist.bar(geo, [0., 0.54, 0.24], [1.66, 0.17, 0.22], 0., GOLD);
        for digit in -1..=1 {
            let knuckle = fist.offset([digit as f32 * 0.56, 0., 0.]);
            knuckle.plate(
                geo,
                &[
                    [-0.24, 0.39],
                    [0.24, 0.39],
                    [0.24, -0.48],
                    [0., -0.77],
                    [-0.24, -0.48],
                ],
                [0.47, 0.86],
                IRON,
            );
            knuckle.bar(geo, [0., 0.17, 0.46], [0.32, 0.17, 0.14], 0., FLAME);
        }
        fist.bar(geo, [-0.92, -0.19, 0.11], [0.44, 0.86, 0.83], 0.2, OXIDE);
    }
}

fn carrier(geo: &mut Geo) {
    FRONT.plate(
        geo,
        &[
            [-2.21, 0.57],
            [2.21, 0.57],
            [1.23, -1.23],
            [0., -1.86],
            [-1.23, -1.23],
        ],
        [-0.63, 2.07],
        BLUE,
    );
    FRONT.plate(
        geo,
        &[
            [-1.89, 0.09],
            [1.89, 0.09],
            [1.08, -0.86],
            [0., -1.56],
            [-1.08, -0.86],
        ],
        [-0.49, 0.41],
        INK,
    );
    FRONT.plate(
        geo,
        &[[-1.24, 1.76], [1.24, 1.76], [0.77, 0.57], [-0.77, 0.57]],
        [-0.88, 1.31],
        SILVER,
    );
    FRONT.plate(
        geo,
        &[[-1.26, 1.61], [1.26, 1.61], [0.91, 1.18], [-0.91, 1.18]],
        [-0.75, 0.57],
        NIGHT,
    );
    geo.box3([0., 1.79, -1.61], [2.66, 0.11, 1.55], IVORY);
    geo.box3([0., 2.03, -1.54], [0.67, 0.41, 0.73], STEEL);
    geo.box3([0., 2.3, -1.57], [0.115, 0.98, 0.125], INK);
    geo.block([0., 2.51, -1.45], [1.28, 0.22, 0.35], [0., 0.38, 0.], IVORY);
    for step in -2..=2 {
        geo.box3([0.36 * step as f32, 1.41, -0.73], [0.26, 0.14, 0.14], AQUA);
    }
    for sign in SIDES {
        let wing = FRONT.mirror(sign);
        wing.plate(
            geo,
            &[
                [1.1, 0.33],
                [3.79, 1.01],
                [3.91, 0.61],
                [3.43, -0.51],
                [1.73, -0.78],
            ],
            [-0.96, 1.11],
            IRON,
        );
        wing.plate(
            geo,
            &[[2.41, 0.79], [3.75, 2.06], [3.52, 0.78], [2.66, 0.54]],
            [-1.27, 0.81],
            RED,
        );
        wing.bar(geo, [3.33, 1.44, -1.25], [0.65, 0.14, 0.14], 0.72, IVORY);
        wing.plate(
            geo,
            &[
                [0., 1.05],
                [2.26, 1.18],
                [3.95, 1.24],
                [3.8, 0.81],
                [0., 0.45],
            ],
            [-0.38, 2.49],
            IVORY,
        );
        wing.bar(geo, [2.63, 0.78, -0.39], [2.56, 0.18, 0.21], 0.115, RED);
        wing.bar(geo, [1.76, 0.82, -0.22], [0.71, 0.14, 0.27], 0.12, GOLD);
        wing.bar(
            geo,
            [3.619, 1.006, -0.354],
            [0.414, 0.096, 0.134],
            0.119,
            INK,
        );
        wing.bar(
            geo,
            [3.643, 1.005, -0.272],
            [0.219, 0.054, 0.064],
            0.119,
            AQUA,
        );
        wing.rod(
            geo,
            [1.74, 0.637, -1.212],
            [1.74, 1.28, -1.212],
            [0.149, 0.094],
            6,
            IRON,
        );
        wing.rod(
            geo,
            [1.74, 1.26, -1.212],
            [1.74, 1.73, -1.212],
            [0.066, 0.027],
            6,
            RED,
        );
        wing.bar(
            geo,
            [1.731, 1.295, -1.224],
            [0.419, 0.176, 0.211],
            0.,
            SILVER,
        );
        wing.bar(
            geo,
            [1.299, -0.669, -0.311],
            [0.696, 0.128, 0.154],
            0.435,
            RED,
        );
        wing.plate(
            geo,
            &[[0.81, 0.49], [2.33, 0.72], [1.73, -0.61], [0.87, -1.01]],
            [-0.28, 1.25],
            SILVER,
        );
        wing.plate(
            geo,
            &[[0.99, 0.17], [1.93, 0.4], [1.62, -0.22], [0.98, -0.43]],
            [-0.21, 0.22],
            NIGHT,
        );
        for index in 0..3 {
            wing.bar(
                geo,
                [
                    1.17 + 0.23 * index as f32,
                    -0.095 + 0.06 * index as f32,
                    -0.2,
                ],
                [0.13, 0.3, 0.075],
                -0.21,
                AQUA,
            );
        }
        wing.plate(
            geo,
            &[[0., -1.32], [1.41, -0.66], [0.64, -1.54], [0., -1.78]],
            [-0.33, 1.23],
            RED,
        );
        wing.blade(
            geo,
            [1.04, -1.14, -0.64],
            [1.74, -0.54, -0.97],
            [1.96, -2.03, -1.77],
            [1.54, -1.34, -0.71],
            STEEL,
        );
        let engine = wing.offset([2.8, -0.26, 0.]);
        engine.lathe(
            geo,
            12,
            [0., -2.47],
            &[
                (0.74, -2.33, IRON),
                (0.99, -1.28, NIGHT),
                (0.94, -0.31, RUBY),
                (0.85, -0.05, SILVER),
                (0.71, -0.05, IVORY),
                (0.62, -0.14, BLUE),
                (0.54, -0.15, AQUA),
                (0.49, -0.41, TEAL),
                (0., -0.48, INK),
            ],
        );
        for index in 0..6 {
            let fan = engine.spin(index as f32 * PI / 3.);
            fan.blade(
                geo,
                [-0.06, 0.05, -0.29],
                [-0.32, 0.42, -0.34],
                [0.06, 0.51, -0.23],
                [0.05, 0.14, -0.15],
                STEEL,
            );
        }
        engine.disc(geo, [0., 0., -0.11], 0.185, 0.38, 8, IRON);
        engine.disc(geo, [0., 0., -0.07], 0.11, 0.23, 8, AQUA);
    }
}

fn planet(geo: &mut Geo) {
    const PLUM: u32 = 0x551754;
    const CRIMSON: u32 = 0xb33163;
    geo.ell([0., 0., -1.7], [2.19, 2.14, 1.29], 20, 10, INDIGO);
    FRONT.lathe(
        geo,
        20,
        [2.15, -1.51],
        &[
            (2.14, -1.07, PLUM),
            (1.93, -0.79, VIOLET),
            (1.69, -0.67, PLUM),
            (1.24, -0.38, CRIMSON),
            (0.86, -0.34, INK),
        ],
    );
    for index in 0..14 {
        let flare = FRONT.spin(index as f32 * TAU / 14.);
        let extent = if index % 2 == 0 { 2.97 } else { 2.56 };
        flare.blade(
            geo,
            [-0.55, 1.57, -1.14],
            [0.37, 1.96, -1.19],
            [0.24, extent, -1.44],
            [-0.18, 2.06, -0.55],
            CRIMSON,
        );
        flare.blade(
            geo,
            [-0.39, 1.86, -0.86],
            [0.11, 1.72, -0.79],
            [0.24, extent, -1.45],
            [-0.06, 2.11, -0.48],
            PINK,
        );
        flare.blade(
            geo,
            [-0.32, 2.04, -1.09],
            [-0.63, 1.98, -1.36],
            [-0.49, 2.71, -0.94],
            [-0.55, 2.14, -0.79],
            VIOLET,
        );
    }
    let orbit = FRONT.spin(0.34);
    let orbit_point = |index: usize, width: f32| {
        let (sine, cosine) = (TAU * (index % 32) as f32 / 32.).sin_cos();
        orbit.point([
            (3.87 + width) * cosine,
            (1.35 + width) * sine,
            -1.91 - 1.63 * sine,
        ])
    };
    for index in 0..32 {
        let start = orbit_point(index, 0.);
        let end = orbit_point(index + 1, 0.);
        let high = orbit_point(index, 0.104).to_array();
        let low = orbit_point(index + 1, 0.104).to_array();
        geo.quad(start.into(), end.into(), low, high, GOLD);
        geo.quad(high, low, end.into(), start.into(), GOLD);
        if matches!(index, 2 | 15 | 19 | 29) {
            geo.ell(
                start.into(),
                [0.23, 0.23, 0.23],
                6,
                4,
                if index % 2 == 0 { SUN } else { PINK },
            );
        }
    }
    for sign in SIDES {
        let lid = FRONT.mirror(sign);
        lid.plate(
            geo,
            &[
                [0., 1.21],
                [1.33, 0.86],
                [2.4, 0.05],
                [1.18, -0.87],
                [0., -1.18],
            ],
            [-0.27, 0.7],
            INK,
        );
        lid.plate(
            geo,
            &[
                [0., 0.99],
                [1.1, 0.7],
                [2.14, 0.04],
                [1.06, -0.65],
                [0., -1.02],
            ],
            [-0.21, 0.27],
            IVORY,
        );
        lid.plate(
            geo,
            &[
                [0., 1.48],
                [1.04, 1.29],
                [2.31, 0.43],
                [1.43, 0.58],
                [0., 1.18],
            ],
            [-0.37, 0.51],
            PINK,
        );
        lid.blade(
            geo,
            [1.73, 0.24, -0.11],
            [1.97, -0.19, -0.18],
            [2.75, 0.73, -0.21],
            [2.24, 0.11, 0.13],
            NIGHT,
        );
        lid.blade(
            geo,
            [0.04, -1.04, -0.29],
            [1.52, -0.75, -0.26],
            [0.18, -1.85, -0.38],
            [0.36, -1.26, -0.07],
            CRIMSON,
        );
        lid.plate(
            geo,
            &[
                [0.377, -1.147],
                [1.414, -0.764],
                [1.051, -1.32],
                [0.58, -1.53],
            ],
            [-0.198, 0.457],
            PLUM,
        );
        lid.disc(geo, [0.802, -1.171, -0.129], 0.184, 0.179, 6, PINK);
        lid.disc(geo, [0.802, -1.171, -0.08], 0.097, 0.138, 6, GOLD);
        for index in 0..3 {
            let lash = lid.spin(-0.32 * index as f32);
            lash.blade(
                geo,
                [0.04, 1.26, -0.32],
                [0.58, 1.24, -0.2],
                [0.42, 1.96, -0.43],
                [0.22, 1.52, -0.12],
                GOLD,
            );
        }
    }
}

pub fn segment(stage: usize) -> Geo {
    let mut geo = Geo::new();
    let (shell, trim, lamp) = match stage {
        0 => (RED, WINE, GOLD),
        1 => (BLUE, TEAL, AQUA),
        2 => (IVORY, INDIGO, AQUA),
        3 => (GOLD, IRON, FLAME),
        4 => (VIOLET, INDIGO, PINK),
        5 => (IRON, NIGHT, FLAME),
        6 => (SILVER, BLUE, AQUA),
        _ => (0xbb3267, INDIGO, PINK),
    };
    if stage == 0 {
        FRONT.plate(
            &mut geo,
            &[
                [-0.68, 0.27],
                [-0.46, 0.59],
                [0.46, 0.59],
                [0.68, 0.27],
                [0.53, -0.4],
                [0., -0.61],
                [-0.53, -0.4],
            ],
            [0.34, 1.14],
            trim,
        );
        geo.box3([0., 0., 0.36], [1.16, 0.41, 0.17], INK);
        FRONT.plate(
            &mut geo,
            &[
                [-0.69, 0.24],
                [-0.47, 0.61],
                [0.47, 0.61],
                [0.69, 0.24],
                [0., 0.14],
            ],
            [0.49, 1.14],
            shell,
        );
        geo.box3([0., 0.535, 0.274], [0.58, 0.14, 0.55], NIGHT);
        geo.quad(
            [-0.185, 0.496, 0.553],
            [0.185, 0.496, 0.553],
            [0.185, 0.562, 0.553],
            [-0.185, 0.562, 0.553],
            IVORY,
        );
        FRONT.blade(
            &mut geo,
            [-0.55, -0.16, 0.43],
            [0.55, -0.16, 0.43],
            [0., -0.53, 0.38],
            [0., -0.29, 0.56],
            RED,
        );
    } else {
        FRONT.lathe(
            &mut geo,
            8,
            [0.28, -0.57],
            &[
                (0.62, -0.46, trim),
                (0.73, -0.24, shell),
                (0.64, 0.2, shell),
                (0.55, 0.29, trim),
                (0.38, 0.29, NIGHT),
                (0.28, -0.57, INK),
            ],
        );
    }
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        match stage {
            0 => {
                let panel = |across, height| side.point([across, height, 0.45]).into();
                applique(
                    &mut geo,
                    &[
                        panel(0.053, 0.113),
                        panel(0.49, 0.113),
                        panel(0.421, -0.069),
                        panel(0.071, -0.069),
                    ],
                    lamp,
                );
                applique(
                    &mut geo,
                    &[panel(0.053, 0.113), panel(0.49, 0.113), panel(0.49, 0.164)],
                    SUN,
                );
                let stripe = side.offset([0.381, 0.322, 0.494]).spin(0.162);
                stripe.decal(&mut geo, 0.292, 0.064, FLAME);
                side.plate(
                    &mut geo,
                    &[[0.41, 0.154], [0.96, 0.45], [1.052, 0.208], [0.741, -0.053]],
                    [0.19, 0.65],
                    RED,
                );
                side.blade(
                    &mut geo,
                    [0.81, 0.17, -0.31],
                    [1.027, 0.29, 0.12],
                    [1.19, -0.483, 0.16],
                    [0.934, -0.271, 0.13],
                    INK,
                );
                side.blade(
                    &mut geo,
                    [0.885, 0.267, 0.151],
                    [1.043, 0.294, 0.144],
                    [1.154, -0.398, 0.213],
                    [1.072, -0.076, 0.271],
                    RUBY,
                );
                side.blade(
                    &mut geo,
                    [0.946, -0.29, 0.077],
                    [1.169, -0.375, 0.192],
                    [0.986, -0.856, 0.36],
                    [1.009, -0.391, 0.261],
                    IVORY,
                );
                side.blade(
                    &mut geo,
                    [0.405, -0.231, 0.174],
                    [0.572, 0.097, -0.01],
                    [0.737, -0.652, 0.194],
                    [0.683, -0.213, 0.32],
                    IRON,
                );
                side.disc(&mut geo, [0.936, 0.239, 0.218], 0.112, 0.077, 5, NIGHT);
                let bolt = side.offset([0.936, 0.239, 0.222]).spin(PI / 4.);
                bolt.decal(&mut geo, 0.092, 0.092, SILVER);
            }
            1 | 4 | 7 => {
                for direction in SIDES {
                    let fin = side.spin(direction * 0.37);
                    let color = if stage == 4 && sign < 0. { AQUA } else { lamp };
                    fin.blade(
                        &mut geo,
                        [0.46, 0.2, 0.21],
                        [0.52, -0.24, -0.17],
                        [1.018, 0.12, -0.35],
                        [0.83, 0.09, 0.13],
                        color,
                    );
                    fin.bar(&mut geo, [0.52, 0., 0.27], [0.12, 0.2, 0.1], 0., color);
                }
                side.blade(
                    &mut geo,
                    [-0.16, sign * 0.57, 0.19],
                    [0.21, sign * 0.6, -0.26],
                    [0., sign * 0.99, -0.43],
                    [0.1, sign * 0.69, 0.12],
                    shell,
                );
            }
            3 => {
                for index in 0..3 {
                    let jaw = FRONT.spin(index as f32 * TAU / 6. + sign * PI * 0.5);
                    jaw.blade(
                        &mut geo,
                        [-0.38, 0.57, -0.36],
                        [0.32, 0.57, -0.16],
                        [0.23, 0.99, 0.05],
                        [-0.18, 0.71, 0.34],
                        shell,
                    );
                    jaw.blade(
                        &mut geo,
                        [-0.21, 0.67, 0.25],
                        [0.21, 0.57, 0.21],
                        [0., 0.37, 0.53],
                        [0.11, 0.68, 0.29],
                        IVORY,
                    );
                }
            }
            _ => {
                let mount = side.offset([0.73, 0., 0.]);
                mount.plate(
                    &mut geo,
                    &[
                        [-0.19, 0.29],
                        [0.24, 0.48],
                        [0.26, -0.19],
                        [0., -0.39],
                        [-0.21, -0.24],
                    ],
                    [0.28, 0.64],
                    shell,
                );
                mount.bar(&mut geo, [0., 0., 0.28], [0.18, 0.28, 0.11], 0., lamp);
                side.bar(
                    &mut geo,
                    [0., sign * 0.57, 0.19],
                    [0.28, 0.077, 0.26],
                    0.,
                    lamp,
                );
            }
        }
    }
    geo
}

pub fn drone(kind: usize) -> Geo {
    let mut geo = Geo::new();
    let (armor, accent) = match kind {
        0 => (RED, AQUA),
        1 => (VIOLET, PINK),
        _ => (GOLD, FLAME),
    };
    FRONT.lathe(
        &mut geo,
        10,
        [0., -0.35],
        &[
            (0.23, -0.27, NIGHT),
            (0.31, -0.1, armor),
            (0.255, 0.075, INK),
            (0.194, 0.13, IRON),
            (0.156, 0.13, INK),
            (0.132, 0.18, FLAME),
            (0.084, 0.21, SUN),
            (0., 0.23, WHITE),
        ],
    );
    FRONT.plate(
        &mut geo,
        &[
            [-0.273, 0.16],
            [-0.14, 0.31],
            [0.14, 0.31],
            [0.273, 0.16],
            [0., 0.13],
        ],
        [0.12, 0.37],
        armor,
    );
    FRONT.bar(&mut geo, [0., 0.24, 0.114], [0.18, 0.049, 0.045], 0., IVORY);
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.bar(
            &mut geo,
            [0.245, 0.05, 0.068],
            [0.064, 0.11, 0.067],
            -0.15,
            accent,
        );
        match kind {
            0 => {
                side.plate(
                    &mut geo,
                    &[
                        [0.16, 0.09],
                        [0.33, 0.35],
                        [0.55, 0.35],
                        [0.48, 0.03],
                        [0.27, -0.08],
                    ],
                    [-0.09, 0.088],
                    NIGHT,
                );
                side.plate(
                    &mut geo,
                    &[[0.18, 0.08], [0.39, 0.31], [0.516, 0.313], [0.47, 0.11]],
                    [-0.04, 0.08],
                    MINT,
                );
                side.blade(
                    &mut geo,
                    [0.17, -0.04, -0.04],
                    [0.34, -0.1, -0.16],
                    [0.52, -0.39, -0.17],
                    [0.23, -0.24, -0.01],
                    TEAL,
                );
                side.blade(
                    &mut geo,
                    [0.14, -0.05, 0.01],
                    [0.26, -0.14, -0.07],
                    [0.45, -0.31, 0.01],
                    [0.25, -0.19, 0.03],
                    AQUA,
                );
                side.blade(
                    &mut geo,
                    [0.04, -0.14, -0.18],
                    [0.21, -0.15, 0.02],
                    [0., -0.42, -0.13],
                    [0.1, -0.31, 0.11],
                    RUBY,
                );
            }
            1 => {
                let wing = FRONT.spin(sign * PI * 0.5);
                wing.plate(
                    &mut geo,
                    &[
                        [-0.56, 0.19],
                        [-0.22, 0.55],
                        [0.23, 0.32],
                        [0.15, 0.18],
                        [-0.18, 0.14],
                    ],
                    [-0.03, 0.18],
                    INDIGO,
                );
                wing.plate(
                    &mut geo,
                    &[[-0.52, 0.22], [-0.22, 0.51], [0.19, 0.31], [-0.21, 0.25]],
                    [0.016, 0.09],
                    accent,
                );
                wing.blade(
                    &mut geo,
                    [-0.41, 0.27, -0.1],
                    [-0.54, 0.19, 0.04],
                    [-0.64, -0.2, 0.09],
                    [-0.49, 0.08, 0.11],
                    SILVER,
                );
                wing.blade(
                    &mut geo,
                    [0.12, 0.21, -0.06],
                    [0.29, 0.23, -0.18],
                    [0.38, 0.52, -0.12],
                    [0.22, 0.38, 0.08],
                    VIOLET,
                );
                wing.disc(&mut geo, [-0.23, 0.33, 0.08], 0.082, 0.11, 6, MINT);
            }
            _ => {
                side.plate(
                    &mut geo,
                    &[
                        [0.15, 0.24],
                        [0.4, 0.42],
                        [0.575, 0.218],
                        [0.54, -0.23],
                        [0.28, -0.28],
                    ],
                    [0.025, 0.31],
                    armor,
                );
                side.disc(&mut geo, [0.445, 0.04, 0.06], 0.152, 0.18, 8, INK);
                side.disc(&mut geo, [0.445, 0.04, 0.083], 0.083, 0.07, 6, FLAME);
                side.plate(
                    &mut geo,
                    &[[0.15, -0.12], [0.47, -0.17], [0.3, -0.55], [0.14, -0.38]],
                    [0.12, 0.29],
                    IRON,
                );
                side.bar(
                    &mut geo,
                    [0.31, -0.27, 0.12],
                    [0.125, 0.073, 0.053],
                    -0.3,
                    GOLD,
                );
            }
        }
    }
    geo
}

pub fn capsule() -> Geo {
    let mut geo = Geo::new();
    FRONT.lathe(
        &mut geo,
        8,
        [0., -0.145],
        &[
            (0.358, -0.145, INK),
            (0.401, -0.143, TEAL),
            (0.45, -0.143, MINT),
            (0.502, -0.08, AQUA),
            (0.502, 0.08, TEAL),
            (0.45, 0.143, AQUA),
            (0.401, 0.143, MINT),
            (0.358, 0.145, TEAL),
            (0., 0.145, INK),
        ],
    );
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        for row in -1..=1 {
            let at = row as f32;
            side.bar(
                &mut geo,
                [0.012 * at, 0.195 * at, sign * 0.164],
                [0.33, 0.088, 0.044],
                0.,
                MINT,
            );
        }
        for direction in SIDES {
            side.bar(
                &mut geo,
                [-0.129 * direction, 0.097 * direction, sign * 0.16],
                [0.094, 0.14, 0.041],
                -0.121,
                MINT,
            );
        }
        side.bar(&mut geo, [0.48, 0., 0.], [0.113, 0.173, 0.187], 0., AQUA);
    }
    geo
}

type Section = (Point, f32, f32, u32);

fn loft(geo: &mut Geo, axis: Vec3, sides: usize, sections: &[Section]) {
    let vertex = |section: Section, index: usize| {
        let (center, width, height, _) = section;
        let angle = TAU * ((index % sides) as f32 + 0.5) / sides as f32;
        let (sine, cosine) = angle.sin_cos();
        Vec3::from(center) + Vec3::X * (width * cosine) + axis.cross(Vec3::X) * (height * sine)
    };
    for index in 0..sides {
        for pair in sections.windows(2) {
            let first = vertex(pair[0], index).to_array();
            let second = vertex(pair[0], index + 1).to_array();
            let third = vertex(pair[1], index + 1).to_array();
            let last = vertex(pair[1], index).to_array();
            geo.tri(first, second, last, pair[1].3);
            geo.tri(second, third, last, pair[1].3);
        }
        if index > 0 && index + 1 < sides {
            let start = sections[0];
            let end = sections[sections.len() - 1];
            geo.tri(
                vertex(start, 0).into(),
                vertex(start, index + 1).into(),
                vertex(start, index).into(),
                start.3,
            );
            geo.tri(
                vertex(end, 0).into(),
                vertex(end, index).into(),
                vertex(end, index + 1).into(),
                end.3,
            );
        }
    }
}

pub fn emitter() -> Geo {
    let mut geo = Geo::new();
    FRONT.lathe(
        &mut geo,
        12,
        [0., -1.],
        &[
            (0.041, -1., MINT),
            (0.07, -0.986, AQUA),
            (0.086, -0.973, INK),
            (0.094, -0.942, IRON),
            (0.094, -0.872, NIGHT),
            (0.085, -0.861, STEEL),
            (0.076, -0.856, TEAL),
            (0.076, -0.695, AQUA),
            (0.118, -0.676, INK),
            (0.133, -0.635, STEEL),
            (0.124, -0.518, IRON),
            (0.101, -0.5, NIGHT),
            (0.105, -0.43, AQUA),
            (0.127, -0.396, NIGHT),
            (0.115, 0., IRON),
            (0., 0., INK),
        ],
    );
    loft(
        &mut geo,
        Vec3::Z,
        8,
        &[
            ([0., -0.006, -0.65], 0.131, 0.132, INK),
            ([0., -0.009, -0.586], 0.163, 0.148, IVORY),
            ([0., -0.012, -0.443], 0.167, 0.154, IVORY),
            ([0., -0.014, -0.415], 0.15, 0.141, SILVER),
            ([0., -0.016, -0.373], 0.145, 0.14, NIGHT),
            ([0., -0.012, -0.347], 0.16, 0.15, RED),
            ([0., -0.003, -0.206], 0.166, 0.172, RUBY),
            ([0., 0., -0.176], 0.163, 0.168, FLAME),
            ([0., 0., -0.124], 0.161, 0.166, NIGHT),
            ([0., 0., -0.091], 0.167, 0.171, SILVER),
            ([0., 0., -0.013], 0.164, 0.156, IVORY),
        ],
    );
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        loft(
            &mut geo,
            Vec3::Z,
            6,
            &[
                ([sign * 0.111, 0.039, -0.961], 0.018, 0.032, SILVER),
                ([sign * 0.113, 0.054, -0.856], 0.033, 0.078, IVORY),
                ([sign * 0.118, 0.031, -0.794], 0.036, 0.084, RED),
                ([sign * 0.113, 0.014, -0.693], 0.041, 0.09, RUBY),
                ([sign * 0.104, 0.016, -0.637], 0.043, 0.088, NIGHT),
            ],
        );
        side.rod(
            &mut geo,
            [0.096, -0.05, -0.916],
            [0.107, -0.081, -0.566],
            [0.032, 0.058],
            6,
            NIGHT,
        );
        side.rod(
            &mut geo,
            [0.091, 0.079, -0.848],
            [0.083, 0.081, -0.636],
            [0.017, 0.018],
            5,
            AQUA,
        );
        loft(
            &mut geo,
            Vec3::Z,
            6,
            &[
                ([sign * 0.122, -0.006, -0.377], 0.016, 0.066, IRON),
                ([sign * 0.15, 0.005, -0.285], 0.034, 0.077, NIGHT),
                ([sign * 0.149, 0.011, -0.143], 0.035, 0.074, STEEL),
                ([sign * 0.145, 0.012, -0.093], 0.031, 0.075, IRON),
            ],
        );
        side.bar(
            &mut geo,
            [0.162, 0.064, -0.24],
            [0.049, 0.022, 0.167],
            -0.69,
            INK,
        );
        side.bar(
            &mut geo,
            [0.166, 0.073, -0.246],
            [0.025, 0.012, 0.113],
            -0.69,
            RED,
        );
    }
    loft(
        &mut geo,
        Vec3::Z,
        8,
        &[
            ([0., 0.095, -0.717], 0.05, 0.034, STEEL),
            ([0., 0.114, -0.655], 0.077, 0.047, NIGHT),
            ([0., 0.121, -0.54], 0.082, 0.048, IRON),
            ([0., 0.129, -0.507], 0.078, 0.045, NIGHT),
            ([0., 0.129, -0.372], 0.081, 0.051, INK),
            ([0., 0.112, -0.308], 0.058, 0.046, IRON),
        ],
    );
    geo.box3([0., 0.159, -0.59], [0.045, 0.016, 0.134], TEAL);
    geo.box3([0., 0.164, -0.433], [0.081, 0.024, 0.147], NIGHT);
    geo.box3([0., 0.148, -0.319], [0.088, 0.03, 0.052], INK);
    geo.box3([0., 0.149, -0.293], [0.064, 0.011, 0.019], AQUA);
    for step in 0..3 {
        geo.box3(
            [0., 0.176, -0.478 + step as f32 * 0.044],
            [0.061, 0.008, 0.021],
            TEAL,
        );
    }
    let cuff = FRONT.spin(PI / 4.);
    cuff.bar(
        &mut geo,
        [0., 0.149, -0.275],
        [0.124, 0.033, 0.143],
        0.,
        WINE,
    );
    cuff.bar(
        &mut geo,
        [0., 0.163, -0.275],
        [0.108, 0.018, 0.134],
        0.,
        RED,
    );
    cuff.bar(
        &mut geo,
        [0., 0.172, -0.275],
        [0.078, 0.009, 0.104],
        0.,
        INK,
    );
    for step in 0..3 {
        cuff.bar(
            &mut geo,
            [0., 0.177, -0.309 + step as f32 * 0.034],
            [0.061, 0.006, 0.017],
            0.,
            IRON,
        );
    }
    for sign in SIDES {
        cuff.bar(
            &mut geo,
            [0.047 * sign, 0.172, -0.333],
            [0.01, 0.008, 0.011],
            0.,
            SILVER,
        );
    }
    for (index, reach) in [0.183, 0.196, 0.193, 0.18].into_iter().enumerate() {
        let depth = -0.569 + index as f32 * 0.057;
        loft(
            &mut geo,
            Vec3::Y,
            6,
            &[
                ([-0.119, -0.109, depth], 0.034, 0.026, INK),
                ([-reach + 0.011, -0.067, depth], 0.036, 0.028, NIGHT),
                ([-reach, 0.006, depth], 0.031, 0.027, IRON),
                ([-reach + 0.023, 0.045, depth], 0.033, 0.028, NIGHT),
                ([-0.139, 0.069, depth], 0.025, 0.022, INK),
            ],
        );
        geo.block(
            [-reach - 0.021, 0.012, depth],
            [0.019, 0.048, 0.041],
            [0., 0., -0.43],
            if index == 0 { RED } else { STEEL },
        );
    }
    wrist_monitor(&mut geo);
    geo
}

fn wrist_monitor(geo: &mut Geo) {
    let mut scale = 1.;
    let mut height = -0.052;
    for (next_scale, next_height, color) in [
        (1.03, -0.027, NIGHT),
        (1.03, -0.014, RED),
        (0.95, -0.005, IRON),
        (0.9, 0., SILVER),
        (0.82, 0., NIGHT),
        (0.78, -0.004, INK),
    ] {
        for index in 0..SCREEN.len() {
            let start = SCREEN[index];
            let end = SCREEN[(index + 1) % SCREEN.len()];
            let corner = |[across, along]: [f32; 2], scale, height| {
                screen_point(across * scale, along * scale, height)
            };
            geo.quad(
                corner(end, scale, height),
                corner(start, scale, height),
                corner(start, next_scale, next_height),
                corner(end, next_scale, next_height),
                color,
            );
        }
        scale = next_scale;
        height = next_height;
    }
    wrist_screen(geo, height);
    for step in 0..5 {
        meter_cell(geo, step, -0.002, if step < 2 { AQUA } else { IRON });
    }
    chevron(geo, -0.029, -0.002, TEAL);
    chevron(geo, 0.011, -0.002, MINT);
}

const SCREEN: [[f32; 2]; 6] = [
    [-0.079, -0.093],
    [0.054, -0.093],
    [0.079, -0.067],
    [0.079, 0.093],
    [-0.054, 0.093],
    [-0.079, 0.067],
];

fn wrist_screen(geo: &mut Geo, height: f32) {
    let glass = SCREEN.map(|[across, along]| screen_point(across * 0.78, along * 0.78, height));
    for pair in glass[1..].windows(2) {
        geo.tri(glass[0], pair[1], pair[0], 0x07142a);
    }
}

fn screen_point(across: f32, along: f32, height: f32) -> Point {
    FRONT
        .spin(PI / 4.)
        .point([
            across - 0.015,
            0.184 + height - 0.18 * along,
            -0.485 + along + 0.18 * height,
        ])
        .into()
}

fn meter_cell(geo: &mut Geo, step: usize, height: f32, color: u32) {
    let along = 0.048 - step as f32 * 0.023;
    geo.quad(
        screen_point(0.029, along + 0.008, height),
        screen_point(0.052, along + 0.004, height),
        screen_point(0.052, along - 0.012, height),
        screen_point(0.029, along - 0.008, height),
        color,
    );
}

fn chevron(geo: &mut Geo, along: f32, height: f32, color: u32) {
    let point = |across: f32, offset: f32| screen_point(across - 0.017, along + offset, height);
    let tip = point(0., -0.02);
    let notch = point(0., -0.001);
    geo.quad(point(-0.035, 0.02), notch, tip, point(-0.035, 0.001), color);
    geo.quad(notch, point(0.035, 0.02), point(0.035, 0.001), tip, color);
}

pub fn charge(index: usize) -> Geo {
    let mut geo = Geo::new();
    let (glow, core) = match index {
        0 => (AQUA, MINT),
        1 => (0xffab15, 0xffed82),
        _ => (0xff328a, 0xffb5df),
    };
    let point = |across, along| screen_point(across - 0.017, along, 0.002);
    wrist_screen(&mut geo, 0.);
    for step in 0..5 {
        meter_cell(&mut geo, step, 0.001, if step == 4 { core } else { glow });
    }
    let cuff = FRONT.spin(PI / 4.);
    for step in 0..3 {
        cuff.bar(
            &mut geo,
            [0., 0.181, -0.309 + step as f32 * 0.034],
            [0.066, 0.004, 0.018],
            0.,
            glow,
        );
    }
    for sign in SIDES {
        geo.box3([0.04 * sign, 0.167, -0.513], [0.014, 0.02, 0.264], glow);
        geo.box3([0.04 * sign, 0.177, -0.513], [0.006, 0.004, 0.25], core);
    }
    geo.box3([0., 0.169, -0.59], [0.042, 0.01, 0.137], glow);
    geo.box3([0., 0.149, -0.292], [0.067, 0.014, 0.021], glow);
    for step in 0..3 {
        geo.box3(
            [0., 0.181, -0.478 + step as f32 * 0.044],
            [0.062, 0.005, 0.024],
            glow,
        );
    }
    match index {
        0 => {
            for step in -1..=1 {
                let offset = step as f32;
                let outside = offset * 0.031;
                let inside = offset * 0.013;
                let tip = -0.055 + offset.abs() * 0.021;
                geo.quad(
                    point(outside - 0.008, tip),
                    point(inside - 0.005, 0.038),
                    point(inside + 0.005, 0.038),
                    point(outside + 0.008, tip),
                    if step == 0 { core } else { glow },
                );
            }
        }
        1 => {
            for step in -1..=1 {
                chevron(
                    &mut geo,
                    step as f32 * 0.032,
                    0.002,
                    if step == -1 { core } else { glow },
                );
            }
        }
        _ => {
            geo.quad(
                point(-0.009, 0.048),
                point(0.009, 0.048),
                point(0.009, -0.047),
                point(-0.009, -0.047),
                glow,
            );
            geo.quad(
                screen_point(-0.053, -0.022, 0.003),
                screen_point(-0.017, 0.006, 0.003),
                screen_point(0.019, -0.022, 0.003),
                screen_point(-0.017, -0.056, 0.003),
                core,
            );
        }
    }
    geo
}

pub fn pilot() -> Geo {
    let mut geo = Geo::new();
    ace_head(&mut geo);
    flight_suit(&mut geo);
    flight_gloves(&mut geo);
    boots(&mut geo);
    geo
}

pub const SCARF_KNOT: Point = [-0.18, 1.84, -0.1];

pub fn tails() -> Geo {
    let mut geo = Geo::new();
    let mut ribbon = |stations: &[(Point, f32, f32)], colors: [u32; 3]| {
        let fold = |index: usize| {
            let (center, span, roll) = stations[index];
            let edge = Vec3::new(roll, span, -roll);
            let center = Vec3::from(center);
            let notch = if index + 1 == stations.len() {
                0.096
            } else {
                0.
            };
            [
                center + edge,
                center + edge * 0.77,
                center + Vec3::new(notch, -span * 0.23, span * 0.32),
                center - edge,
            ]
            .map(Point::from)
        };
        let mut start = fold(0);
        for index in 1..stations.len() {
            let end = fold(index);
            for (band, color) in colors.into_iter().enumerate() {
                geo.tri(start[band], end[band], start[band + 1], color);
                geo.tri(end[band], end[band + 1], start[band + 1], color);
            }
            start = end;
        }
    };
    ribbon(
        &[
            ([0., 0., 0.], 0.044, 0.),
            ([-0.16, -0.033, -0.085], 0.057, -0.012),
            ([-0.33, -0.069, -0.133], 0.047, 0.017),
            ([-0.54, -0.163, -0.16], 0.042, -0.021),
            ([-0.75, -0.093, -0.21], 0.055, 0.016),
            ([-0.99, 0.006, -0.25], 0.048, -0.042),
        ],
        [FLAME, RED, WINE],
    );
    ribbon(
        &[
            ([0., 0., 0.], 0.058, 0.),
            ([-0.137, 0.074, -0.008], 0.084, 0.025),
            ([-0.304, 0.124, -0.062], 0.094, -0.006),
            ([-0.502, 0.118, -0.073], 0.087, -0.023),
            ([-0.694, 0.118, -0.025], 0.087, 0.038),
            ([-0.88, 0.233, -0.067], 0.091, 0.024),
            ([-1.037, 0.261, -0.122], 0.084, -0.009),
            ([-1.22, 0.229, -0.189], 0.071, -0.037),
        ],
        [FLAME, RED, RUBY],
    );
    geo
}

fn applique(geo: &mut Geo, outline: &[Point], color: u32) {
    let first = Vec3::from(outline[0]);
    for pair in outline[1..].windows(2) {
        let second = Vec3::from(pair[0]);
        let third = Vec3::from(pair[1]);
        if (second - first).cross(third - first).z > 0. {
            geo.tri(first.into(), pair[0], pair[1], color);
        } else {
            geo.tri(first.into(), pair[1], pair[0], color);
        }
    }
}

fn expression(geo: &mut Geo) {
    for sign in SIDES {
        let eye = |geo: &mut Geo, line: &[[f32; 2]], depth: f32, color| {
            let project =
                |[across, height]: [f32; 2]| [sign * across, height, depth - across * 0.535];
            for pair in line[1..].windows(2) {
                applique(
                    geo,
                    &[project(line[0]), project(pair[0]), project(pair[1])],
                    color,
                );
            }
        };
        eye(
            geo,
            &[
                [0.018, 2.127],
                [0.117, 2.171],
                [0.166, 2.154],
                [0.11, 2.148],
                [0.031, 2.108],
            ],
            0.248,
            INK,
        );
        eye(
            geo,
            &[
                [0.029, 2.092],
                [0.098, 2.117],
                [0.163, 2.121],
                [0.129, 2.059],
                [0.059, 2.05],
            ],
            0.247,
            INK,
        );
        eye(
            geo,
            &[
                [0.035, 2.087],
                [0.091, 2.101],
                [0.14, 2.103],
                [0.124, 2.06],
                [0.061, 2.053],
            ],
            0.25,
            WHITE,
        );
        eye(
            geo,
            &[
                [0.058, 2.094],
                [0.11, 2.106],
                [0.114, 2.074],
                [0.101, 2.056],
                [0.073, 2.054],
                [0.059, 2.07],
            ],
            0.253,
            INK,
        );
        eye(
            geo,
            &[
                [0.068, 2.071],
                [0.107, 2.076],
                [0.099, 2.058],
                [0.078, 2.058],
            ],
            0.256,
            0x0ac8c4,
        );
        eye(
            geo,
            &[
                [0.073, 2.095],
                [0.093, 2.099],
                [0.088, 2.079],
                [0.071, 2.078],
            ],
            0.259,
            WHITE,
        );
        eye(
            geo,
            &[
                [0.099, 2.033],
                [0.152, 2.053],
                [0.144, 2.04],
                [0.109, 2.022],
            ],
            0.245,
            0xe05843,
        );
    }
    FRONT.blade(
        geo,
        [-0.018, 2.029, 0.211],
        [0.018, 2.028, 0.212],
        [0., 2.089, 0.214],
        [0., 2.036, 0.245],
        0xf6a175,
    );
    applique(
        geo,
        &[
            [-0.054, 1.995, 0.211],
            [0.019, 1.99, 0.212],
            [0.073, 2.009, 0.203],
            [0.037, 1.976, 0.209],
            [-0.014, 1.977, 0.208],
        ],
        0x762c32,
    );
    applique(
        geo,
        &[
            [-0.034, 1.991, 0.214],
            [0.049, 1.994, 0.216],
            [0.022, 1.983, 0.214],
        ],
        WHITE,
    );
}

fn ace_head(geo: &mut Geo) {
    const SKIN: u32 = 0xffbc86;
    const HAIR: u32 = 0x17182c;
    const LOCK: u32 = 0x34334d;
    loft(
        geo,
        Vec3::Y,
        12,
        &[
            ([0., 1.902, 0.117], 0.04, 0.055, 0xd17456),
            ([0., 1.949, 0.058], 0.125, 0.141, SKIN),
            ([0., 2.026, 0.04], 0.19, 0.177, SKIN),
            ([0., 2.12, 0.035], 0.201, 0.182, SKIN),
            ([0., 2.195, 0.013], 0.196, 0.178, SKIN),
            ([0., 2.27, 0.], 0.141, 0.156, 0xf29a6e),
        ],
    );
    expression(geo);
    geo.ell([0., 2.119, -0.087], [0.236, 0.247, 0.187], 12, 7, HAIR);
    loft(
        geo,
        Vec3::Y,
        12,
        &[
            ([0., 1.986, -0.12], 0.197, 0.132, NIGHT),
            ([0., 2.08, -0.105], 0.255, 0.175, RUBY),
            ([0., 2.23, -0.074], 0.269, 0.223, IVORY),
            ([0., 2.329, -0.05], 0.231, 0.217, IVORY),
            ([0., 2.388, -0.03], 0.149, 0.142, IVORY),
            ([0., 2.4, -0.027], 0.061, 0.071, WHITE),
        ],
    );
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.rod(
            geo,
            [0.161, 2.101, -0.016],
            [0.27, 2.101, -0.016],
            [0.145, 0.133],
            10,
            NIGHT,
        );
        side.rod(
            geo,
            [0.266, 2.101, -0.016],
            [0.293, 2.101, -0.016],
            [0.114, 0.09],
            10,
            RED,
        );
        side.rod(
            geo,
            [0.292, 2.101, -0.016],
            [0.304, 2.101, -0.016],
            [0.071, 0.059],
            8,
            IVORY,
        );
        side.rod(
            geo,
            [0.302, 2.101, -0.016],
            [0.315, 2.101, -0.016],
            [0.043, 0.042],
            8,
            TEAL,
        );
        side.plate(
            geo,
            &[[0.176, 2.17], [0.236, 2.25], [0.287, 2.065], [0.184, 1.951]],
            [0.104, 0.09],
            IVORY,
        );
        let headset = side.offset([0.252, 2.106, 0.076]);
        headset.lathe(
            geo,
            10,
            [0.074, 0.],
            &[
                (0.071, 0.043, RUBY),
                (0.061, 0.057, NIGHT),
                (0.048, 0.059, INK),
                (0.043, 0.062, AQUA),
                (0.034, 0.062, TEAL),
                (0., 0.067, 0x0cc3bb),
            ],
        );
        headset.bar(
            geo,
            [0.016, 0.013, 0.066],
            [0.009, 0.028, 0.005],
            0.46,
            MINT,
        );
        side.plate(
            geo,
            &[
                [0.193, 2.004],
                [0.25, 2.042],
                [0.229, 1.996],
                [0.188, 1.981],
            ],
            [0.126, 0.083],
            SILVER,
        );
        side.blade(
            geo,
            [0.127, 2.19, 0.148],
            [0.224, 2.23, 0.099],
            [0.17, 2.016, 0.136],
            [0.191, 2.144, 0.182],
            HAIR,
        );
        side.blade(
            geo,
            [0.139, 2.124, -0.17],
            [0.213, 2.056, -0.101],
            [0.261, 1.93, -0.31],
            [0.191, 1.988, -0.192],
            LOCK,
        );
        side.blade(
            geo,
            [0.151, 2.055, -0.13],
            [0.162, 1.962, 0.01],
            [0.2, 1.869, -0.18],
            [0.138, 1.954, -0.16],
            HAIR,
        );
    }
    swept_hair(geo);
    FRONT.rod(
        geo,
        [-0.258, 2.052, 0.057],
        [-0.209, 1.975, 0.179],
        [0.019, 0.015],
        5,
        INK,
    );
    FRONT.rod(
        geo,
        [-0.214, 1.978, 0.173],
        [-0.102, 1.974, 0.225],
        [0.016, 0.011],
        5,
        INK,
    );
    geo.ell([-0.112, 1.976, 0.222], [0.042, 0.024, 0.026], 7, 4, NIGHT);
    geo.box3([-0.113, 1.977, 0.246], [0.036, 0.011, 0.007], AQUA);

    let visor = |angle: f32, height: f32, width: f32, depth: f32| {
        let (sine, cosine) = angle.sin_cos();
        [sine * width, height - (1. - cosine) * 0.065, cosine * depth]
    };
    let bands = [
        (2.21, 0.237, 0.222, INK),
        (2.224, 0.258, 0.232, NIGHT),
        (2.238, 0.258, 0.234, AQUA),
        (2.282, 0.26, 0.234, 0x056176),
        (2.326, 0.249, 0.211, TEAL),
        (2.343, 0.238, 0.201, AQUA),
        (2.356, 0.226, 0.179, NIGHT),
    ];
    for index in -5..5 {
        let angle = index as f32 * 0.296;
        let next = angle + 0.296;
        for pair in bands.windows(2) {
            let (base, width, depth, _) = pair[0];
            let (end, span, radius, color) = pair[1];
            geo.quad(
                visor(angle, base, width, depth),
                visor(next, base, width, depth),
                visor(next, end, span, radius),
                visor(angle, end, span, radius),
                color,
            );
        }
    }
    for step in [0., 0.044] {
        applique(
            geo,
            &[
                [0.03 + step, 2.246, 0.241 - step * 0.24],
                [0.068 + step, 2.312, 0.224 - step * 0.38],
                [0.095 + step, 2.307, 0.218 - step * 0.39],
                [0.053 + step, 2.247, 0.236 - step * 0.26],
            ],
            MINT,
        );
    }
    FRONT.blade(
        geo,
        [-0.144, 2.243, 0.133],
        [0.082, 2.241, 0.171],
        [-0.105, 2.082, 0.218],
        [-0.067, 2.214, 0.267],
        HAIR,
    );
    FRONT.blade(
        geo,
        [-0.052, 2.239, 0.21],
        [0.127, 2.218, 0.182],
        [-0.017, 2.117, 0.228],
        [0.061, 2.193, 0.253],
        LOCK,
    );
    FRONT.blade(
        geo,
        [0.04, 2.228, 0.182],
        [0.19, 2.194, 0.136],
        [0.138, 2.13, 0.176],
        [0.132, 2.209, 0.239],
        HAIR,
    );
    FRONT.blade(
        geo,
        [-0.193, 2.2, 0.115],
        [-0.053, 2.252, 0.205],
        [-0.196, 2.088, 0.166],
        [-0.161, 2.199, 0.217],
        HAIR,
    );
    FRONT.blade(
        geo,
        [-0.09, 2.217, 0.192],
        [-0.152, 2.122, 0.142],
        [-0.351, 2.247, 0.191],
        [-0.201, 2.185, 0.219],
        LOCK,
    );
    FRONT.blade(
        geo,
        [-0.143, 2.23, 0.155],
        [-0.094, 2.176, 0.227],
        [-0.302, 2.33, 0.134],
        [-0.178, 2.246, 0.214],
        HAIR,
    );
    FRONT.blade(
        geo,
        [-0.122, 2.198, 0.193],
        [-0.087, 2.219, 0.174],
        [-0.199, 2.026, 0.176],
        [-0.156, 2.13, 0.223],
        HAIR,
    );
    FRONT.blade(
        geo,
        [-0.154, 2.176, 0.164],
        [-0.149, 2.116, 0.194],
        [-0.307, 2.153, 0.179],
        [-0.226, 2.151, 0.204],
        HAIR,
    );
    applique(
        geo,
        &[
            [-0.334, 2.238, 0.199],
            [-0.186, 2.196, 0.225],
            [-0.144, 2.202, 0.234],
            [-0.187, 2.224, 0.221],
        ],
        0x525779,
    );
    applique(
        geo,
        &[
            [-0.155, 2.118, 0.224],
            [-0.14, 2.181, 0.241],
            [-0.114, 2.201, 0.244],
        ],
        0x535277,
    );
    applique(
        geo,
        &[
            [-0.099, 2.169, 0.263],
            [-0.073, 2.219, 0.27],
            [-0.05, 2.223, 0.27],
        ],
        0x454764,
    );
    applique(
        geo,
        &[
            [-0.008, 2.144, 0.245],
            [0.038, 2.205, 0.253],
            [0.062, 2.202, 0.26],
        ],
        0x505173,
    );
    applique(
        geo,
        &[
            [0.1, 2.205, 0.232],
            [0.141, 2.192, 0.23],
            [0.15, 2.168, 0.209],
        ],
        LOCK,
    );
}

fn swept_hair(geo: &mut Geo) {
    let midnight = 0x16182e;
    let sheen = 0x464c79;
    for (root, elbow, tip, ridge, color) in [
        (
            [-0.204, 2.278, 0.029],
            [-0.013, 2.366, -0.1],
            [-0.17, 2.503, -0.012],
            [-0.105, 2.427, 0.092],
            NIGHT,
        ),
        (
            [-0.191, 2.32, -0.045],
            [-0.022, 2.318, 0.125],
            [0.081, 2.534, -0.064],
            [-0.061, 2.45, 0.081],
            midnight,
        ),
        (
            [-0.137, 2.346, 0.09],
            [0.145, 2.296, -0.113],
            [0.269, 2.548, -0.12],
            [0.066, 2.453, 0.115],
            NIGHT,
        ),
        (
            [-0.043, 2.358, 0.135],
            [0.196, 2.248, 0.038],
            [0.446, 2.468, -0.143],
            [0.182, 2.416, 0.095],
            midnight,
        ),
        (
            [0.044, 2.337, 0.151],
            [0.204, 2.219, -0.101],
            [0.402, 2.337, -0.206],
            [0.219, 2.335, 0.117],
            NIGHT,
        ),
        (
            [0.138, 2.262, -0.082],
            [0.195, 2.162, -0.165],
            [0.366, 2.194, -0.231],
            [0.261, 2.266, 0.002],
            midnight,
        ),
        (
            [0.149, 2.099, -0.183],
            [0.179, 1.947, -0.097],
            [0.353, 1.999, -0.286],
            [0.238, 1.983, -0.035],
            NIGHT,
        ),
    ] {
        FRONT.blade(geo, root, elbow, tip, ridge, color);
    }
    applique(
        geo,
        &[
            [-0.105, 2.38, 0.141],
            [-0.051, 2.451, 0.117],
            [0.046, 2.501, -0.009],
            [-0.033, 2.433, 0.138],
        ],
        sheen,
    );
    applique(
        geo,
        &[
            [-0.048, 2.369, 0.159],
            [0.066, 2.458, 0.133],
            [0.217, 2.523, -0.043],
            [0.08, 2.433, 0.132],
        ],
        0x373a65,
    );
    applique(
        geo,
        &[
            [0.064, 2.366, 0.136],
            [0.182, 2.42, 0.105],
            [0.401, 2.461, -0.084],
            [0.19, 2.391, 0.107],
        ],
        sheen,
    );
    applique(
        geo,
        &[
            [0.126, 2.467, 0.084],
            [0.264, 2.545, -0.109],
            [0.177, 2.484, 0.027],
        ],
        0x66729b,
    );
    applique(
        geo,
        &[
            [0.153, 2.317, 0.146],
            [0.208, 2.331, 0.13],
            [0.319, 2.344, -0.031],
        ],
        0x393e63,
    );
}

fn flight_suit(geo: &mut Geo) {
    loft(
        geo,
        Vec3::Y,
        12,
        &[
            ([0.027, 1.006, 0.], 0.177, 0.131, NIGHT),
            ([0.027, 1.115, 0.], 0.249, 0.164, NIGHT),
            ([0.027, 1.207, 0.], 0.218, 0.149, IRON),
            ([0.012, 1.35, 0.], 0.219, 0.144, NIGHT),
            ([0., 1.46, 0.], 0.268, 0.159, RUBY),
            ([-0.014, 1.61, 0.016], 0.307, 0.199, NIGHT),
            ([-0.016, 1.733, 0.], 0.334, 0.177, NIGHT),
            ([-0.012, 1.792, 0.], 0.238, 0.147, IRON),
            ([0., 1.806, 0.], 0.136, 0.129, NIGHT),
        ],
    );
    geo.box3([0., 1.582, -0.187], [0.433, 0.481, 0.162], IRON);
    FRONT.rod(
        geo,
        [0., 1.734, 0.],
        [0., 2.021, 0.],
        [0.133, 0.111],
        8,
        0xcd6c55,
    );
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        side.plate(
            geo,
            &[
                [0.022, 1.483],
                [0.264, 1.639],
                [0.243, 1.518],
                [0.064, 1.421],
            ],
            [0.176, 0.11],
            RUBY,
        );
        side.plate(
            geo,
            &[
                [0.034, 1.604],
                [0.204, 1.747],
                [0.301, 1.701],
                [0.209, 1.587],
                [0.046, 1.5],
            ],
            [0.215, 0.124],
            IVORY,
        );
        if sign < 0. {
            side.bar(geo, [0.177, 1.657, 0.217], [0.131, 0.036, 0.018], 0.31, RED);
            side.bar(
                geo,
                [0.185, 1.611, 0.218],
                [0.087, 0.018, 0.016],
                0.31,
                IRON,
            );
            side.bar(
                geo,
                [0.244, 1.668, 0.212],
                [0.018, 0.035, 0.017],
                0.31,
                RUBY,
            );
        }
        side.plate(
            geo,
            &[
                [0.041, 1.455],
                [0.271, 1.579],
                [0.216, 1.305],
                [0.089, 1.274],
            ],
            [0.158, 0.147],
            NIGHT,
        );
        for row in 0..2 {
            let height = 1.34 + row as f32 * 0.063;
            side.bar(
                geo,
                [0.144, height, 0.159],
                [0.157, 0.045, 0.024],
                0.24,
                IRON,
            );
        }
        let pouch = side.offset([0.205, 1.099, 0.18]).spin(0.19);
        pouch.plate(
            geo,
            &[
                [-0.093, 0.122],
                [0.081, 0.126],
                [0.102, -0.062],
                [0.058, -0.117],
                [-0.079, -0.093],
            ],
            [0., 0.207],
            NIGHT,
        );
        pouch.plate(
            geo,
            &[
                [-0.092, 0.098],
                [0.085, 0.101],
                [0.089, 0.],
                [0., -0.034],
                [-0.088, -0.009],
            ],
            [0.027, 0.076],
            RUBY,
        );
        pouch.bar(geo, [0., 0.009, 0.027], [0.048, 0.155, 0.026], 0., INK);
        pouch.bar(geo, [0., -0.031, 0.042], [0.073, 0.065, 0.019], 0., STEEL);
        pouch.bar(geo, [0., -0.031, 0.052], [0.046, 0.038, 0.011], 0., NIGHT);
        pouch.bar(geo, [0.004, -0.019, 0.058], [0.015, 0.039, 0.009], 0., GOLD);
        pouch.bar(geo, [-0.053, 0.068, 0.032], [0.043, 0.015, 0.01], 0., IVORY);
        side.bar(geo, [0.248, 1.523, -0.181], [0.088, 0.353, 0.201], 0., RED);
    }
    FRONT.bar(geo, [0., 1.478, 0.164], [0.044, 0.413, 0.069], 0., INK);
    FRONT.plate(
        geo,
        &[[-0.104, 1.743], [0.11, 1.743], [0., 1.528]],
        [0.214, 0.061],
        RUBY,
    );
    FRONT.plate(
        geo,
        &[[-0.061, 1.696], [0.064, 1.696], [0., 1.591]],
        [0.231, 0.06],
        GOLD,
    );
    FRONT.plate(
        geo,
        &[[-0.043, 1.687], [0.045, 1.687], [0., 1.618]],
        [0.242, 0.023],
        NIGHT,
    );
    FRONT.bar(geo, [0., 1.666, 0.244], [0.038, 0.016, 0.012], 0., AQUA);
    let strap = FRONT.offset([0.06, 1.514, 0.224]).spin(-0.687);
    strap.bar(geo, [0., 0., -0.028], [0.087, 0.622, 0.073], 0., INK);
    strap.bar(geo, [0., 0., 0.011], [0.063, 0.614, 0.013], 0., 0x363951);
    strap.bar(geo, [-0.023, 0., 0.018], [0.007, 0.61, 0.006], 0., STEEL);
    strap.bar(geo, [0., 0.245, 0.018], [0.093, 0.053, 0.021], 0., NIGHT);
    strap.bar(geo, [0., 0.25, 0.031], [0.065, 0.016, 0.009], 0., RED);
    let clasp = strap.offset([0., 0.061, 0.024]);
    clasp.plate(
        geo,
        &[
            [-0.052, 0.063],
            [0.051, 0.063],
            [0.066, 0.044],
            [0.066, -0.058],
            [-0.061, -0.058],
            [-0.061, 0.043],
        ],
        [0.014, 0.045],
        STEEL,
    );
    clasp.bar(geo, [0., 0., 0.016], [0.083, 0.082, 0.009], 0., INK);
    clasp.bar(geo, [0., -0.011, 0.022], [0.078, 0.023, 0.013], 0., GOLD);
    clasp.bar(
        geo,
        [-0.012, 0.049, 0.018],
        [0.061, 0.009, 0.008],
        0.,
        SILVER,
    );
    for chip in [-0.022, -0.007] {
        clasp.bar(geo, [0.048, chip, 0.018], [0.02, 0.006, 0.005], 0.53, IRON);
    }
    for keeper in [-0.251, -0.197] {
        strap.bar(geo, [0., keeper, 0.021], [0.102, 0.044, 0.026], 0., WINE);
        strap.bar(geo, [0., keeper, 0.033], [0.068, 0.027, 0.012], 0., RED);
    }
    FRONT.bar(geo, [0.022, 1.233, 0.], [0.487, 0.11, 0.327], -0.051, INK);
    FRONT.bar(
        geo,
        [0.022, 1.233, 0.16],
        [0.156, 0.123, 0.069],
        -0.051,
        STEEL,
    );
    FRONT.bar(geo, [0.022, 1.233, 0.2], [0.11, 0.077, 0.02], -0.051, NIGHT);
    FRONT.bar(
        geo,
        [0.022, 1.233, 0.216],
        [0.077, 0.037, 0.02],
        -0.051,
        AQUA,
    );
    let belt = FRONT.offset([0.022, 1.233, 0.196]).spin(-0.051);
    belt.bar(
        geo,
        [-0.021, 0.049, 0.002],
        [0.093, 0.013, 0.009],
        0.,
        SILVER,
    );
    belt.bar(geo, [0.047, -0.049, 0.002], [0.049, 0.01, 0.009], 0., IRON);
    for sign in SIDES {
        belt.bar(
            geo,
            [sign * 0.066, 0., 0.003],
            [0.012, 0.021, 0.01],
            0.46,
            IRON,
        );
        let side = FRONT.mirror(sign);
        side.plate(
            geo,
            &[
                [0.106, 1.71],
                [0.193, 1.876],
                [0.321, 1.901],
                [0.269, 1.756],
                [0.15, 1.665],
            ],
            [0.089, 0.209],
            NIGHT,
        );
        side.bar(
            geo,
            [0.253, 1.876, 0.088],
            [0.117, 0.014, 0.02],
            0.207,
            GOLD,
        );
    }
    loft(
        geo,
        Vec3::Y,
        10,
        &[
            ([-0.018, 1.721, 0.023], 0.173, 0.167, WINE),
            ([-0.026, 1.802, 0.021], 0.245, 0.192, RUBY),
            ([-0.016, 1.873, 0.011], 0.213, 0.175, RED),
            ([-0.013, 1.917, 0.], 0.161, 0.141, FLAME),
        ],
    );
    FRONT.plate(
        geo,
        &[
            [-0.21, 1.87],
            [0.182, 1.775],
            [0.099, 1.703],
            [-0.168, 1.781],
        ],
        [0.201, 0.127],
        RED,
    );
    let knot = FRONT.offset(SCARF_KNOT).spin(-0.41);
    knot.plate(
        geo,
        &[
            [-0.094, 0.038],
            [0., 0.1],
            [0.095, 0.063],
            [0.074, -0.076],
            [-0.04, -0.09],
        ],
        [0.156, 0.25],
        RUBY,
    );
    knot.bar(geo, [0., 0.003, 0.159], [0.07, 0.167, 0.04], -0.14, RED);
    FRONT.blade(
        geo,
        [-0.203, 1.858, 0.163],
        [0.174, 1.85, 0.119],
        [-0.019, 1.755, 0.235],
        [-0.053, 1.822, 0.233],
        RED,
    );
    FRONT.blade(
        geo,
        [-0.086, 1.762, 0.189],
        [0.077, 1.71, 0.224],
        [0.196, 1.867, 0.144],
        [0.131, 1.796, 0.224],
        RUBY,
    );
    applique(
        geo,
        &[
            [-0.184, 1.843, 0.203],
            [-0.069, 1.811, 0.24],
            [0.112, 1.837, 0.211],
            [-0.006, 1.801, 0.241],
        ],
        0xff6726,
    );
}

fn flight_gloves(geo: &mut Geo) {
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        let elbow = if sign < 0. {
            [0.437, 1.33, -0.018]
        } else {
            [0.551, 1.497, 0.202]
        };
        side.rod(geo, [0.317, 1.668, 0.], elbow, [0.128, 0.09], 8, NIGHT);
        geo.ell(side.point(elbow).into(), [0.106, 0.1, 0.093], 8, 4, IRON);
        side.plate(
            geo,
            &[
                [0.227, 1.701],
                [0.284, 1.796],
                [0.407, 1.765],
                [0.484, 1.635],
                [0.297, 1.565],
            ],
            [0.135, 0.301],
            IVORY,
        );
        let patch = side.offset([0.393, 1.647, 0.157]).spin(0.42);
        patch.plate(
            geo,
            &[
                [-0.102, 0.084],
                [0.094, 0.084],
                [0.094, -0.061],
                [0., -0.122],
                [-0.102, -0.061],
            ],
            [0., 0.248],
            INK,
        );
        patch.plate(
            geo,
            &[
                [-0.085, 0.074],
                [0.079, 0.074],
                [0.079, -0.048],
                [0., -0.098],
                [-0.085, -0.048],
            ],
            [0.025, 0.034],
            RUBY,
        );
        patch.bar(geo, [0., 0.051, 0.026], [0.135, 0.014, 0.008], 0., RED);
        for index in -1..=1 {
            patch.bar(
                geo,
                [index as f32 * 0.038, -0.003, 0.027],
                [0.021, 0.076, 0.011],
                0.291,
                IVORY,
            );
        }
        patch.bar(geo, [0., -0.061, 0.027], [0.047, 0.012, 0.01], 0., GOLD);
        if sign < 0. {
            side.bar(
                geo,
                [0.384, 1.487, 0.059],
                [0.165, 0.073, 0.077],
                0.365,
                INK,
            );
            side.bar(
                geo,
                [0.387, 1.485, 0.097],
                [0.164, 0.034, 0.018],
                0.365,
                IRON,
            );
        }
    }
    loft(
        geo,
        Vec3::Y,
        8,
        &[
            ([-0.445, 1.011, 0.153], 0.087, 0.081, INK),
            ([-0.445, 1.068, 0.122], 0.106, 0.107, RUBY),
            ([-0.45, 1.089, 0.106], 0.117, 0.123, AQUA),
            ([-0.452, 1.203, 0.062], 0.136, 0.152, NIGHT),
            ([-0.449, 1.287, 0.015], 0.148, 0.153, IVORY),
            ([-0.428, 1.34, 0.], 0.12, 0.115, SILVER),
        ],
    );
    FRONT.plate(
        geo,
        &[
            [-0.531, 1.303],
            [-0.409, 1.34],
            [-0.373, 1.175],
            [-0.461, 1.117],
            [-0.515, 1.185],
        ],
        [0.218, 0.109],
        IVORY,
    );
    FRONT.bar(
        geo,
        [-0.451, 1.242, 0.219],
        [0.103, 0.071, 0.021],
        0.14,
        INK,
    );
    for index in -1..=1 {
        FRONT.bar(
            geo,
            [
                -0.452 + index as f32 * 0.025,
                1.241 + index as f32 * 0.004,
                0.233,
            ],
            [0.014, 0.045, 0.014],
            -0.28,
            AQUA,
        );
    }
    geo.ell([-0.437, 0.969, 0.167], [0.108, 0.124, 0.095], 8, 5, NIGHT);
    let glove = FRONT.offset([-0.444, 0.992, 0.241]).spin(-0.21);
    glove.plate(
        geo,
        &[
            [-0.1, 0.055],
            [0.069, 0.062],
            [0.088, -0.057],
            [-0.084, -0.043],
        ],
        [0.023, 0.077],
        RUBY,
    );
    glove.bar(geo, [-0.009, 0.026, 0.027], [0.138, 0.022, 0.01], 0., INK);
    for index in 0..4 {
        let across = -0.075 + index as f32 * 0.045;
        let bend = if index == 0 { 0.015 } else { 0. };
        glove.bar(
            geo,
            [across, -0.052 + bend, 0.003],
            [0.043, 0.078, 0.056],
            0.,
            NIGHT,
        );
        glove.bar(
            geo,
            [across, -0.031 + bend, 0.037],
            [0.034, 0.041, 0.021],
            0.,
            STEEL,
        );
        glove.rod(
            geo,
            [across, -0.08 + bend, 0.005],
            [across, -0.119 + bend, -0.013],
            [0.021, 0.018],
            5,
            0xffb480,
        );
    }
    FRONT.rod(
        geo,
        [-0.367, 1.012, 0.189],
        [-0.335, 0.943, 0.229],
        [0.047, 0.035],
        6,
        INK,
    );
    loft(
        geo,
        Vec3::Y,
        8,
        &[
            ([0.557, 1.437, 0.19], 0.086, 0.084, INK),
            ([0.561, 1.526, 0.206], 0.118, 0.105, RUBY),
            ([0.536, 1.63, 0.21], 0.116, 0.122, IVORY),
            ([0.438, 1.809, 0.202], 0.102, 0.092, IVORY),
            ([0.417, 1.853, 0.199], 0.103, 0.107, RED),
            ([0.401, 1.887, 0.189], 0.088, 0.084, INK),
        ],
    );
    FRONT.bar(geo, [0.508, 1.69, 0.31], [0.091, 0.169, 0.053], 0.42, NIGHT);
    let display = FRONT.offset([0.508, 1.69, 0.338]).spin(0.42);
    display.bar(geo, [0., 0., 0.], [0.072, 0.147, 0.015], 0., STEEL);
    display.bar(geo, [0., 0., 0.009], [0.059, 0.134, 0.011], 0., INK);
    for step in -1..=1 {
        display.bar(
            geo,
            [0., step as f32 * 0.035, 0.016],
            [0.037, 0.022, 0.009],
            0.21,
            AQUA,
        );
    }
    geo.ell([0.362, 1.949, 0.153], [0.094, 0.111, 0.094], 8, 5, NIGHT);
    FRONT.plate(
        geo,
        &[[0.313, 1.97], [0.38, 2.039], [0.446, 1.968], [0.383, 1.889]],
        [0.257, 0.069],
        RUBY,
    );
    FRONT.bar(
        geo,
        [0.382, 1.958, 0.257],
        [0.068, 0.021, 0.015],
        0.66,
        IVORY,
    );
    FRONT.bar(
        geo,
        [0.392, 1.934, 0.257],
        [0.044, 0.014, 0.015],
        0.66,
        IVORY,
    );
    for index in 0..2 {
        let delta = 0.045 * index as f32;
        FRONT.rod(
            geo,
            [0.321 + delta, 1.966, 0.156],
            [0.302 + delta, 2.054, 0.112],
            [0.035, 0.031],
            6,
            IRON,
        );
        FRONT.rod(
            geo,
            [0.302 + delta, 2.051, 0.116],
            [0.292 + delta, 2.119 - 0.019 * index as f32, 0.074],
            [0.032, 0.026],
            6,
            0xffb480,
        );
        FRONT.bar(
            geo,
            [0.315 + delta, 2.011, 0.174],
            [0.032, 0.044, 0.024],
            0.32,
            STEEL,
        );
        FRONT.rod(
            geo,
            [0.397 + delta, 1.95, 0.136],
            [0.387 + delta, 2.009, 0.086],
            [0.036, 0.031],
            6,
            INK,
        );
    }
    FRONT.rod(
        geo,
        [0.315, 1.923, 0.164],
        [0.266, 1.969, 0.168],
        [0.048, 0.031],
        6,
        NIGHT,
    );
    FRONT.rod(
        geo,
        [0.269, 1.964, 0.167],
        [0.26, 2.011, 0.154],
        [0.031, 0.025],
        6,
        0xffb480,
    );
}

fn boots(geo: &mut Geo) {
    for sign in SIDES {
        let side = FRONT.mirror(sign);
        let (knee, ankle, forward) = if sign < 0. {
            (0.246, 0.336, 0.076)
        } else {
            (0.213, 0.296, -0.08)
        };
        let joint = [sign * knee, 0.617, forward + 0.059];
        loft(
            geo,
            Vec3::Y,
            8,
            &[
                (joint, 0.103, 0.112, INK),
                ([sign * knee, 0.697, forward + 0.062], 0.116, 0.124, IRON),
                (
                    [sign * (knee - 0.01), 0.755, forward + 0.049],
                    0.127,
                    0.128,
                    RED,
                ),
                (
                    [sign * (knee - 0.03), 0.857, forward + 0.031],
                    0.142,
                    0.144,
                    IVORY,
                ),
                ([sign * 0.16, 0.987, forward * 0.45], 0.151, 0.153, SILVER),
                ([sign * 0.126 + 0.023, 1.119, 0.], 0.144, 0.141, NIGHT),
            ],
        );
        let leg = side.offset([knee, 0.61, forward]);
        leg.bar(geo, [0.084, 0.256, 0.065], [0.061, 0.214, 0.081], 0.24, RED);
        leg.bar(geo, [0.113, 0.257, 0.074], [0.038, 0.157, 0.089], 0.22, INK);
        leg.bar(
            geo,
            [0.112, 0.278, 0.121],
            [0.018, 0.073, 0.018],
            0.22,
            GOLD,
        );
        geo.ell(joint, [0.124, 0.123, 0.123], 8, 4, NIGHT);
        leg.plate(
            geo,
            &[
                [-0.111, 0.049],
                [-0.06, 0.11],
                [0.084, 0.088],
                [0.107, -0.034],
                [0.01, -0.119],
                [-0.091, -0.051],
            ],
            [0.197, 0.12],
            IRON,
        );
        leg.plate(
            geo,
            &[
                [-0.092, 0.052],
                [0.079, 0.052],
                [0.058, -0.037],
                [0., -0.072],
                [-0.084, -0.024],
            ],
            [0.215, 0.073],
            IVORY,
        );
        leg.bar(geo, [0., 0.022, 0.213], [0.094, 0.022, 0.016], 0., RED);
        loft(
            geo,
            Vec3::Y,
            8,
            &[
                ([sign * ankle, 0.124, forward - 0.03], 0.11, 0.126, IRON),
                ([sign * ankle, 0.233, forward - 0.031], 0.103, 0.127, NIGHT),
                (
                    [sign * (ankle - 0.01), 0.273, forward - 0.034],
                    0.122,
                    0.143,
                    RUBY,
                ),
                (
                    [sign * (ankle - 0.03), 0.418, forward - 0.028],
                    0.139,
                    0.158,
                    IVORY,
                ),
                (
                    [sign * (knee + 0.019), 0.5, forward + 0.008],
                    0.141,
                    0.155,
                    SILVER,
                ),
                (
                    [sign * (knee + 0.014), 0.542, forward + 0.021],
                    0.132,
                    0.146,
                    RED,
                ),
                (joint, 0.109, 0.113, NIGHT),
            ],
        );
        leg.plate(
            geo,
            &[
                [-0.074, -0.096],
                [0.082, -0.066],
                [0.133, -0.248],
                [0.043, -0.359],
                [-0.023, -0.289],
            ],
            [0.143, 0.126],
            IVORY,
        );
        leg.bar(
            geo,
            [0.041, -0.194, 0.148],
            [0.049, 0.18, 0.021],
            0.205,
            RED,
        );
        let foot = side.offset([ankle, 0., forward]);
        loft(
            geo,
            Vec3::Y,
            8,
            &[
                (
                    [sign * (ankle + 0.024), 0., forward + 0.072],
                    0.147,
                    0.266,
                    INK,
                ),
                (
                    [sign * (ankle + 0.024), 0.048, forward + 0.072],
                    0.151,
                    0.266,
                    NIGHT,
                ),
                (
                    [sign * (ankle + 0.024), 0.074, forward + 0.072],
                    0.147,
                    0.256,
                    RUBY,
                ),
                (
                    [sign * (ankle + 0.031), 0.127, forward + 0.072],
                    0.142,
                    0.231,
                    IVORY,
                ),
                (
                    [sign * (ankle + 0.019), 0.166, forward + 0.046],
                    0.129,
                    0.193,
                    STEEL,
                ),
                ([sign * ankle, 0.214, forward - 0.024], 0.105, 0.115, NIGHT),
            ],
        );
        foot.bar(geo, [0.019, 0.155, 0.18], [0.162, 0.048, 0.087], 0., RED);
        foot.bar(geo, [0.115, 0.174, 0.006], [0.041, 0.092, 0.16], 0., IRON);
        foot.bar(geo, [0.143, 0.171, 0.015], [0.019, 0.04, 0.077], 0., AQUA);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cast_fits_handheld_triangle_budgets() {
        for stage in 0..8 {
            assert!((1..=2600).contains(&boss(stage).count()), "boss {stage}");
            assert!(
                (1..=240).contains(&segment(stage).count()),
                "segment {stage}"
            );
        }
        for kind in 0..3 {
            assert!((1..=520).contains(&drone(kind).count()), "drone {kind}");
        }
        assert!((1..=5300).contains(&pilot().count()));
        assert!((1..=90).contains(&tails().count()));
        assert!((1..=1550).contains(&emitter().count()));
        for index in 0..3 {
            assert!((1..=240).contains(&charge(index).count()), "charge {index}");
        }
        assert!(capsule().count() > 0);
    }
}
