use crate::mesh::Geo;
use glam::{Vec2, Vec3};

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
const SIDES: [f32; 2] = [-1., 1.];

type Point = [f32; 3];
type Section = (Point, f32, f32, u32);

const HEX: &[[f32; 2]] = &[
    [-0.62, -1.],
    [0.62, -1.],
    [1., 0.],
    [0.62, 1.],
    [-0.62, 1.],
    [-1., 0.],
];
const OCT: &[[f32; 2]] = &[
    [-0.58, -1.],
    [0.58, -1.],
    [1., -0.58],
    [1., 0.58],
    [0.58, 1.],
    [-0.58, 1.],
    [-1., 0.58],
    [-1., -0.58],
];

fn shell(geo: &mut Geo, axis: Vec3, profile: &[[f32; 2]], sections: &[Section]) {
    let count = profile.len();
    let first = sections[0];
    let last = sections[sections.len() - 1];
    let edge = |index: usize, section: Section| {
        let [width, height] = profile[index % count];
        let (center, across, rise, _) = section;
        (Vec3::from(center) + Vec3::X * (width * across) + axis.cross(Vec3::X) * (height * rise))
            .to_array()
    };
    for index in 0..count {
        let next = index + 1;
        for pair in sections.windows(2) {
            let (near, far) = (pair[0], pair[1]);
            let start = edge(index, near);
            let end = edge(next, near);
            let upper = edge(next, far);
            let lower = edge(index, far);
            geo.tri(start, end, upper, far.3);
            geo.tri(start, upper, lower, far.3);
        }
        if index > 0 && next < count {
            geo.tri(
                edge(0, first),
                edge(next, first),
                edge(index, first),
                first.3,
            );
            geo.tri(edge(0, last), edge(index, last), edge(next, last), last.3);
        }
    }
}

fn panel(geo: &mut Geo, side: f32, shape: &[[f32; 2]], [back, front]: [f32; 2], color: u32) {
    let count = shape.len();
    let start = Vec2::from(shape[0]);
    let turn = (Vec2::from(shape[1]) - start).perp_dot(Vec2::from(shape[2]) - start);
    let edge = |index: usize, depth| {
        let slot = if side * turn < 0. {
            count - index
        } else {
            index
        };
        let [width, height] = shape[slot % count];
        [side * width, height, depth]
    };
    let shade = ((color & 0xfefefe) >> 1) + ((color & 0xfcfcfc) >> 2);
    for index in 0..count {
        let next = index + 1;
        if back < front {
            geo.quad(
                edge(index, back),
                edge(next, back),
                edge(next, front),
                edge(index, front),
                shade,
            );
        }
        if index > 0 && next < count {
            geo.tri(edge(0, front), edge(index, front), edge(next, front), color);
            if back < front {
                geo.tri(edge(0, back), edge(next, back), edge(index, back), shade);
            }
        }
    }
}

fn helmet(geo: &mut Geo) {
    shell(
        geo,
        Vec3::Y,
        OCT,
        &[
            ([0., 1.62, 0.095], 0.133, 0.145, INK),
            ([0., 1.76, 0.095], 0.215, 0.202, NIGHT),
            ([0., 1.84, 0.09], 0.236, 0.216, IRON),
            ([0., 1.973, 0.09], 0.245, 0.23, INK),
            ([0., 2.045, 0.068], 0.25, 0.244, RED),
            ([0., 2.138, 0.048], 0.163, 0.17, RUBY),
        ],
    );
    for side in SIDES {
        panel(
            geo,
            side,
            &[[0.17, 1.79], [0.265, 1.83], [0.314, 2.107], [0.195, 2.014]],
            [-0.07, 0.18],
            WINE,
        );
        panel(
            geo,
            side,
            &[[0.22, 1.92], [0.272, 1.946], [0.314, 2.107], [0.202, 2.01]],
            [0.19, 0.19],
            FLAME,
        );
        let rim = |height: f32, depth| {
            [
                side * (0.27 + 0.177 * (height - 1.83)),
                height,
                side * depth + 0.052,
            ]
        };
        for height in [1.877, 1.935, 1.993] {
            geo.quad(
                rim(height, -0.081),
                rim(height + 0.027, -0.081),
                rim(height + 0.027, 0.081),
                rim(height, 0.081),
                FLAME,
            );
        }
        panel(
            geo,
            side,
            &[
                [0.005, 1.965],
                [0.213, 2.008],
                [0.178, 1.873],
                [0.052, 1.849],
            ],
            [0.202, 0.335],
            INK,
        );
        panel(
            geo,
            side,
            &[
                [0.012, 1.928],
                [0.207, 1.976],
                [0.145, 1.894],
                [0.057, 1.888],
            ],
            [0.35, 0.35],
            AQUA,
        );
        panel(
            geo,
            side,
            &[
                [0.032, 1.923],
                [0.162, 1.951],
                [0.113, 1.907],
                [0.054, 1.905],
            ],
            [0.352, 0.352],
            MINT,
        );
        panel(
            geo,
            side,
            &[[0., 1.95], [0.232, 2.007], [0.16, 2.069], [0., 2.031]],
            [0.23, 0.361],
            RED,
        );
        panel(
            geo,
            side,
            &[
                [0.106, 1.745],
                [0.203, 1.801],
                [0.226, 1.936],
                [0.126, 1.846],
            ],
            [0.156, 0.308],
            RUBY,
        );
    }
    shell(
        geo,
        Vec3::Z,
        HEX,
        &[
            ([0., 1.782, 0.236], 0.137, 0.098, INK),
            ([0., 1.782, 0.322], 0.132, 0.098, NIGHT),
            ([0., 1.777, 0.394], 0.091, 0.078, STEEL),
        ],
    );
    for vent in -1..=1 {
        let across = vent as f32 * 0.043;
        geo.quad(
            [across - 0.012, 1.729, 0.396],
            [across + 0.012, 1.729, 0.396],
            [across + 0.015, 1.824, 0.396],
            [across - 0.015, 1.824, 0.396],
            INK,
        );
    }
    panel(
        geo,
        1.,
        &[[-0.052, 2.15], [0.052, 2.15], [0., 2.025]],
        [0.1, 0.329],
        FLAME,
    );
}

pub fn runner() -> Geo {
    let mut geo = Geo::new();
    shell(
        &mut geo,
        Vec3::Y,
        OCT,
        &[
            ([0., 0.731, 0.], 0.156, 0.128, INK),
            ([0., 0.875, 0.], 0.29, 0.19, NIGHT),
            ([0., 0.971, 0.], 0.274, 0.181, IRON),
            ([0., 1.01, 0.], 0.198, 0.127, INK),
            ([0., 1.21, 0.028], 0.23, 0.156, NIGHT),
        ],
    );
    geo.box3([0., 0.913, 0.182], [0.218, 0.119, 0.054], INK);
    geo.quad(
        [-0.068, 0.888, 0.214],
        [0.068, 0.888, 0.214],
        [0.068, 0.938, 0.214],
        [-0.068, 0.938, 0.214],
        GOLD,
    );
    shell(
        &mut geo,
        Vec3::Y,
        OCT,
        &[
            ([0., 1.09, 0.022], 0.216, 0.165, INK),
            ([0., 1.21, 0.023], 0.312, 0.206, IRON),
            ([0., 1.384, 0.034], 0.374, 0.222, WINE),
            ([0., 1.532, 0.032], 0.41, 0.238, RED),
            ([0., 1.625, 0.02], 0.321, 0.198, RUBY),
            ([0., 1.675, 0.015], 0.164, 0.145, NIGHT),
        ],
    );
    for side in SIDES {
        panel(
            &mut geo,
            side,
            &[
                [0.21, 1.56],
                [0.38, 1.72],
                [0.518, 1.688],
                [0.633, 1.474],
                [0.395, 1.433],
            ],
            [-0.183, 0.159],
            RUBY,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.21, 1.564],
                [0.379, 1.718],
                [0.518, 1.685],
                [0.557, 1.619],
            ],
            [0.165, 0.165],
            FLAME,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.405, 1.483],
                [0.515, 1.519],
                [0.55, 1.574],
                [0.421, 1.546],
            ],
            [0.18, 0.18],
            GOLD,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.068, 1.412],
                [0.355, 1.55],
                [0.277, 1.338],
                [0.123, 1.243],
            ],
            [0.157, 0.273],
            RED,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.139, 1.413],
                [0.351, 1.543],
                [0.314, 1.461],
                [0.163, 1.365],
            ],
            [0.275, 0.275],
            FLAME,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.151, 0.956],
                [0.267, 0.982],
                [0.333, 0.819],
                [0.216, 0.788],
            ],
            [-0.106, 0.144],
            WINE,
        );
    }
    shell(
        &mut geo,
        Vec3::Z,
        OCT,
        &[
            ([0., 1.372, 0.188], 0.191, 0.191, NIGHT),
            ([0., 1.372, 0.292], 0.196, 0.196, INK),
            ([0., 1.372, 0.335], 0.153, 0.153, STEEL),
            ([0., 1.372, 0.338], 0.124, 0.124, INK),
            ([0., 1.372, 0.36], 0.102, 0.102, FLAME),
            ([0., 1.372, 0.372], 0.072, 0.072, SUN),
            ([0., 1.372, 0.382], 0.046, 0.046, WHITE),
        ],
    );
    helmet(&mut geo);
    geo.box3([0., 1.392, -0.182], [0.362, 0.303, 0.105], NIGHT);
    for height in [1.315, 1.39, 1.465] {
        geo.quad(
            [0.125, height - 0.018, -0.237],
            [-0.125, height - 0.018, -0.237],
            [-0.125, height + 0.018, -0.237],
            [0.125, height + 0.018, -0.237],
            STEEL,
        );
    }
    geo
}

pub fn leg(side: f32) -> Geo {
    let mut geo = Geo::new();
    let knee = 0.032 * side;
    let ankle = 0.047 * side;
    shell(
        &mut geo,
        Vec3::Y,
        HEX,
        &[
            ([knee, -0.404, 0.108], 0.097, 0.089, INK),
            ([0.012 * side, -0.185, 0.047], 0.146, 0.142, IRON),
            ([0., 0.023, 0.], 0.124, 0.122, NIGHT),
        ],
    );
    geo.tube(
        [knee - 0.132, -0.387, 0.096],
        [knee + 0.132, -0.387, 0.096],
        0.104,
        0.104,
        5,
        INK,
    );
    shell(
        &mut geo,
        Vec3::Y,
        HEX,
        &[
            ([ankle, -0.737, -0.058], 0.083, 0.08, INK),
            ([ankle, -0.552, 0.025], 0.12, 0.13, NIGHT),
            ([knee, -0.431, 0.083], 0.106, 0.116, RUBY),
        ],
    );
    panel(
        &mut geo,
        side,
        &[
            [-0.062, -0.335],
            [0.143, -0.321],
            [0.106, -0.454],
            [-0.045, -0.486],
        ],
        [0.121, 0.223],
        RED,
    );
    shell(
        &mut geo,
        Vec3::Y,
        HEX,
        &[
            ([ankle, -0.84, 0.035], 0.145, 0.223, INK),
            ([ankle, -0.785, 0.035], 0.144, 0.222, IRON),
            ([ankle, -0.665, -0.067], 0.126, 0.1, NIGHT),
        ],
    );
    geo.quad(
        [ankle - 0.078, -0.77, 0.232],
        [ankle + 0.078, -0.77, 0.232],
        [ankle + 0.078, -0.74, 0.176],
        [ankle - 0.078, -0.74, 0.176],
        RED,
    );
    geo
}

pub fn arm(side: f32) -> Geo {
    let mut geo = Geo::new();
    let elbow = side * 0.081;
    shell(
        &mut geo,
        Vec3::Y,
        HEX,
        &[
            ([elbow, -0.386, -0.122], 0.092, 0.088, NIGHT),
            ([side * 0.052, -0.205, -0.047], 0.139, 0.13, IRON),
            ([0., 0.049, 0.], 0.128, 0.14, WINE),
        ],
    );
    geo.tube(
        [elbow - 0.119, -0.36, -0.109],
        [elbow + 0.119, -0.36, -0.109],
        0.113,
        0.113,
        4,
        INK,
    );
    shell(
        &mut geo,
        Vec3::Z,
        HEX,
        &[
            ([elbow, -0.368, -0.081], 0.124, 0.12, NIGHT),
            ([side * 0.066, -0.363, 0.083], 0.151, 0.148, RED),
            ([side * 0.049, -0.359, 0.132], 0.145, 0.134, FLAME),
            ([side * 0.022, -0.342, 0.213], 0.096, 0.093, INK),
        ],
    );
    shell(
        &mut geo,
        Vec3::Z,
        HEX,
        &[
            ([side * 0.024, -0.334, 0.183], 0.113, 0.11, INK),
            ([0., -0.313, 0.371], 0.139, 0.116, IRON),
        ],
    );
    geo.quad(
        [-0.084, -0.321, 0.375],
        [0.084, -0.321, 0.375],
        [0.072, -0.247, 0.375],
        [-0.072, -0.247, 0.375],
        AQUA,
    );
    for slot in -1..=1 {
        let across = slot as f32 * 0.051;
        geo.quad(
            [across - 0.008, -0.429, 0.375],
            [across + 0.008, -0.429, 0.375],
            [across + 0.008, -0.349, 0.375],
            [across - 0.008, -0.349, 0.375],
            INK,
        );
    }
    geo
}

const SPREAD: &[[f32; 4]] = &[
    [0.272, 0.204, 0.326, 0.38],
    [-0.106, 0.204, -0.204, 0.38],
    [-0.139, 0.171, -0.319, 0.265],
    [-0.139, 0.118, -0.319, 0.028],
    [-0.109, 0.088, -0.203, -0.088],
    [0.203, 0.088, 0.109, -0.088],
    [0.319, -0.028, 0.139, -0.118],
    [0.319, -0.265, 0.139, -0.171],
    [0.204, -0.38, 0.106, -0.204],
    [-0.326, -0.38, -0.272, -0.204],
];
const RAPID: &[[f32; 4]] = &[
    [-0.363, -0.35, -0.185, -0.35],
    [-0.363, 0.36, -0.185, 0.045],
    [-0.194, 0.36, -0.117, -0.05],
    [0., 0.103, 0., -0.21],
    [0.194, 0.36, 0.117, -0.05],
    [0.363, 0.36, 0.185, 0.045],
    [0.363, -0.35, 0.185, -0.35],
];
const LASER: &[[f32; 4]] = &[
    [-0.069, 0.38, -0.294, 0.38],
    [-0.069, -0.168, -0.294, -0.38],
    [0.34, -0.168, 0.287, -0.38],
];

fn letter(geo: &mut Geo, stroke: &[[f32; 4]], face: u32, edge: u32) {
    let ends = |[start_x, start_y, end_x, end_y]: [f32; 4]| {
        let vertex = |across: f32, height: f32, depth: f32| {
            [
                0.96 * across + 0.102 * height,
                0.96 * height + 0.4 * (depth - 0.185),
                depth,
            ]
        };
        [
            vertex(start_x, start_y, 0.215),
            vertex(end_x, end_y, 0.215),
            vertex(end_x, end_y, 0.13),
            vertex(start_x, start_y, 0.13),
        ]
    };
    let [first, second, third, fourth] = ends(stroke[0]);
    geo.quad(first, fourth, third, second, edge);
    for pair in stroke.windows(2) {
        let [start, end, back, base] = ends(pair[0]);
        let [next, tip, lower, heel] = ends(pair[1]);
        geo.quad(start, end, tip, next, face);
        geo.quad(end, back, lower, tip, edge);
        geo.quad(start, next, heel, base, edge);
    }
    let [first, second, third, fourth] = ends(stroke[stroke.len() - 1]);
    geo.quad(first, second, third, fourth, edge);
}

pub fn badge(index: usize) -> Geo {
    let mut geo = Geo::new();
    let (stroke, light, shade) = match index {
        0 => (SPREAD, AQUA, 0x0689a7),
        1 => (RAPID, 0xffa31c, 0xd94418),
        _ => (LASER, 0xff3899, 0xb31962),
    };
    shell(
        &mut geo,
        Vec3::Z,
        OCT,
        &[
            ([0., 0., -0.215], 0.45, 0.45, NIGHT),
            ([0., 0., -0.171], 0.534, 0.534, STEEL),
            ([0., 0., -0.072], 0.625, 0.625, IRON),
            ([0., 0., 0.024], 0.625, 0.625, NIGHT),
            ([0., 0., 0.085], 0.591, 0.591, GOLD),
            ([0., 0., 0.113], 0.553, 0.553, SUN),
            ([0., 0., 0.139], 0.532, 0.532, IRON),
            ([0., 0., 0.159], 0.497, 0.497, light),
            ([0., 0., 0.13], 0.46, 0.46, INK),
        ],
    );
    for side in SIDES {
        panel(
            &mut geo,
            side,
            &[[0.47, -0.224], [0.846, 0.061], [1.05, 0.53], [0.49, 0.327]],
            [-0.124, 0.021],
            INK,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.524, -0.12],
                [0.834, 0.124],
                [1.02, 0.504],
                [0.532, 0.293],
            ],
            [0.018, 0.049],
            light,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.606, 0.144],
                [0.979, 0.414],
                [1.02, 0.504],
                [0.563, 0.323],
            ],
            [0.054, 0.054],
            IVORY,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.495, -0.405],
                [0.797, -0.188],
                [0.91, 0.023],
                [0.533, -0.152],
            ],
            [-0.143, -0.047],
            shade,
        );
        panel(
            &mut geo,
            side,
            &[[0.55, -0.322], [0.78, -0.173], [0.91, 0.023], [0.59, -0.17]],
            [-0.041, -0.041],
            light,
        );
        geo.box3([side * 0.605, 0., 0.044], [0.103, 0.218, 0.146], STEEL);
        geo.box3([side * 0.605, 0., 0.115], [0.073, 0.128, 0.034], SUN);
        panel(
            &mut geo,
            side,
            &[
                [0.291, 0.592],
                [0.359, 0.579],
                [0.509, 0.414],
                [0.305, 0.565],
            ],
            [0.115, 0.115],
            WHITE,
        );
    }
    letter(&mut geo, stroke, light, shade);
    geo
}

fn rotor(geo: &mut Geo, side: f32) {
    let across = side * 1.35;
    let hub = |depth| [across, 0.096, depth];
    let ring = &[
        [-0.414, -1.],
        [0.414, -1.],
        [1., -0.414],
        [1., 0.414],
        [0.414, 1.],
        [-0.414, 1.],
        [-1., 0.414],
        [-1., -0.414],
    ];
    shell(
        geo,
        Vec3::Z,
        ring,
        &[
            (hub(-0.446), 0.349, 0.349, NIGHT),
            (hub(-0.332), 0.468, 0.468, IRON),
            (hub(-0.082), 0.5, 0.5, RUBY),
            (hub(0.081), 0.485, 0.485, RED),
            (hub(0.142), 0.417, 0.417, IVORY),
            (hub(0.137), 0.376, 0.376, STEEL),
            (hub(0.083), 0.335, 0.335, INK),
        ],
    );
    for blade in 0..6 {
        let angle = std::f32::consts::TAU * blade as f32 / 6.;
        let point = |radius: f32, offset: f32, depth| {
            let (sine, cosine) = (angle + side * offset).sin_cos();
            [across + radius * cosine, 0.096 + radius * sine, depth]
        };
        let root = point(0.085, 0., 0.146);
        let front = point(0.34, 0.6, 0.112);
        let end = point(0.305, 1.01, 0.125);
        let spine = point(0.229, 0.755, 0.165);
        let [lead, trail] = if side > 0. {
            [front, end]
        } else {
            [end, front]
        };
        geo.tri(root, lead, spine, SILVER);
        geo.tri(lead, trail, spine, AQUA);
        geo.tri(root, spine, trail, STEEL);
    }
    shell(
        geo,
        Vec3::Z,
        HEX,
        &[
            (hub(0.089), 0.148, 0.133, IRON),
            (hub(0.185), 0.123, 0.106, IRON),
            (hub(0.221), 0.08, 0.074, SUN),
        ],
    );
    panel(
        geo,
        side,
        &[
            [1.132, -0.294],
            [1.263, -0.537],
            [1.51, -0.49],
            [1.6, -0.282],
        ],
        [-0.28, -0.024],
        NIGHT,
    );
    panel(
        geo,
        side,
        &[
            [1.254, -0.486],
            [1.284, -0.592],
            [1.463, -0.544],
            [1.497, -0.45],
        ],
        [-0.244, -0.051],
        AQUA,
    );
    panel(
        geo,
        side,
        &[
            [1.09, 0.521],
            [1.168, 0.608],
            [1.572, 0.608],
            [1.649, 0.508],
        ],
        [-0.275, 0.103],
        GOLD,
    );
}

fn star(geo: &mut Geo) {
    let point = |index: usize, depth| {
        let angle = std::f32::consts::TAU * (index % 10) as f32 / 10.;
        let radius = if index.is_multiple_of(2) {
            0.424
        } else {
            0.208
        };
        [-angle.sin() * radius, angle.cos() * radius - 0.033, depth]
    };
    for index in 0usize..10 {
        let next = index + 1;
        let color = if index.is_multiple_of(2) { SUN } else { GOLD };
        geo.quad(
            point(index, 0.458),
            point(next, 0.458),
            point(next, 0.532),
            point(index, 0.532),
            FLAME,
        );
        geo.tri(
            point(index, 0.532),
            point(next, 0.532),
            [0., -0.033, 0.64],
            color,
        );
    }
}

pub fn courier() -> Geo {
    let mut geo = Geo::new();
    shell(
        &mut geo,
        Vec3::Z,
        OCT,
        &[
            ([0., 0., -0.64], 0.72, 0.402, INK),
            ([0., 0., -0.454], 0.874, 0.528, STEEL),
            ([0., 0., -0.217], 0.923, 0.548, RED),
            ([0., 0., -0.138], 0.935, 0.553, GOLD),
            ([0., 0., 0.129], 0.945, 0.561, RUBY),
            ([0., 0., 0.319], 0.859, 0.568, RED),
            ([0., 0., 0.413], 0.71, 0.548, IVORY),
            ([0., 0., 0.45], 0.556, 0.512, RED),
            ([0., 0., 0.48], 0.493, 0.451, NIGHT),
        ],
    );
    geo.box3([0., 0.55, -0.013], [0.792, 0.2, 0.597], RUBY);
    geo.box3([0., 0.603, 0.196], [0.579, 0.093, 0.269], IVORY);
    geo.box3([0., -0.583, 0.024], [0.785, 0.134, 0.621], NIGHT);
    for side in SIDES {
        rotor(&mut geo, side);
        panel(
            &mut geo,
            side,
            &[
                [0.586, 0.232],
                [0.875, 0.083],
                [1.114, 0.42],
                [1.005, 0.644],
                [0.756, 0.541],
            ],
            [-0.35, 0.021],
            IVORY,
        );
        panel(
            &mut geo,
            side,
            &[[0.829, 0.353], [0.96, 0.365], [1.005, 0.644], [0.77, 0.542]],
            [0.023, 0.023],
            RED,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.557, -0.332],
                [0.88, -0.197],
                [0.88, 0.197],
                [0.557, 0.332],
            ],
            [0.216, 0.46],
            INK,
        );
        for row in -1..=1 {
            let height = row as f32 * 0.13;
            panel(
                &mut geo,
                side,
                &[
                    [0.593, height + 0.018],
                    [0.593, height + 0.121],
                    [0.831, height + 0.006],
                    [0.831, height - 0.076],
                ],
                [0.465, 0.465],
                SUN,
            );
        }
        panel(
            &mut geo,
            side,
            &[
                [0.339, -0.57],
                [0.756, -0.36],
                [0.906, -0.497],
                [0.642, -0.644],
            ],
            [-0.324, 0.364],
            RED,
        );
        panel(
            &mut geo,
            side,
            &[
                [0.435, -0.59],
                [0.629, -0.626],
                [0.854, -0.502],
                [0.766, -0.444],
            ],
            [0.372, 0.372],
            IVORY,
        );
    }
    star(&mut geo);
    geo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcade_models_fit_handheld_budgets() {
        assert!((1..=660).contains(&runner().count()));
        for side in SIDES {
            assert!((1..=130).contains(&leg(side).count()));
            assert!((1..=120).contains(&arm(side).count()));
        }
        assert!((1..=700).contains(&courier().count()));
        for index in 0..3 {
            assert!((1..=420).contains(&badge(index).count()));
        }
    }
}
