use crate::mesh::Geo;
use std::f32::consts::TAU;

const INK: u32 = 0x111d30;
const STEEL: u32 = 0x455576;
const PLATE: u32 = 0x7887a0;
const EDGE: u32 = 0xcbd0bd;
const RED: u32 = 0xdf3323;
const AMBER: u32 = 0xffaf27;
const GLOW: u32 = 0xfff787;

pub fn door(side: f32) -> Geo {
    let mut wall = Geo::new();
    let outer = side * 5.15;
    wall.box3([side * 2.95, -0.05, -0.5], [5.9, 6.8, 0.96], INK);
    wall.box3([side * 2.82, 0.68, 0.], [5.48, 4.96, 0.27], STEEL);
    for row in 0..7 {
        let height = row as f32 * 0.58 - 1.18;
        wall.box3(
            [side * 2.96, height, 0.18],
            [3.31, 0.44, 0.18],
            if row % 2 == 0 { 0x586887 } else { STEEL },
        );
        wall.box3(
            [side * 2.96, height + 0.22, 0.18],
            [3.31, 0.05, 0.21],
            PLATE,
        );
    }
    wall.box3([side * 2.55, -1.76, 0.26], [5.08, 0.32, 0.48], INK);
    wall.box3([side * 2.55, 2.67, 0.22], [5.09, 0.83, 0.42], INK);
    for index in 0..8 {
        let start = side * (index as f32 * 0.55 + 0.24);
        wall.quad(
            [start, 2.38, 0.45],
            [start + side * 0.26, 2.38, 0.45],
            [start + side * 0.58, 2.92, 0.45],
            [start + side * 0.32, 2.92, 0.45],
            AMBER,
        );
    }
    wall.box3([side * 2.94, 3.25, -0.07], [5.82, 0.29, 1.48], PLATE);
    wall.box3([side * 2.65, 3.42, -0.04], [5.25, 0.05, 1.48], EDGE);
    wall.box3([outer, 0.42, -0.25], [1.61, 7.17, 2.18], INK);
    wall.box3([outer, 0.52, 0.85], [1.29, 5.84, 0.31], STEEL);
    wall.box3([outer - side * 0.54, 0.48, 1.03], [0.11, 5.74, 0.12], EDGE);
    wall.box3([outer, 2.86, 0.95], [1.16, 0.65, 0.26], RED);
    wall.box3([outer, 2.88, 1.13], [0.91, 0.18, 0.15], GLOW);
    for row in 0..5 {
        wall.box3(
            [outer, 1.86 - row as f32 * 0.28, 1.05],
            [0.84, 0.16, 0.11],
            INK,
        );
    }
    wall.box3([outer, 4.14, -0.16], [1.94, 0.38, 2.58], PLATE);
    wall.box3([outer, 4.63, -0.17], [0.58, 0.72, 0.54], RED);
    wall.box3([outer, 4.96, -0.17], [0.47, 0.24, 0.47], GLOW);
    wall.box3([side * 4.08, 4.39, -0.76], [0.10, 3.15, 0.1], INK);
    wall.box3([side * 4.08, 5.88, -0.76], [0.14, 0.31, 0.14], RED);
    for sign in [-1., 1.] {
        wall.block(
            [side * 2.72, sign * 1.22, 0.52],
            [3.21, 0.33, 0.38],
            [0., 0., side * sign * 0.54],
            INK,
        );
        wall.block(
            [side * 2.72, sign * 1.22, 0.73],
            [3.08, 0.12, 0.08],
            [0., 0., side * sign * 0.54],
            PLATE,
        );
        wall.block(
            [side * 2.87, sign * 0.21, 0.77],
            [0.94, 0.17, 0.16],
            [0., 0., side * sign * 0.5],
            AMBER,
        );
    }
    wall.box3([side * 0.38, 0.33, 0.14], [0.67, 4.93, 0.54], RED);
    wall.box3([side * 0.31, 0.33, 0.45], [0.09, 4.87, 0.09], AMBER);
    wall
}

pub fn lock() -> Geo {
    let mut iris = Geo::new();
    for (depth, outer, inner, color) in [
        (0.40, 1.91, 1.72, INK),
        (0.65, 1.72, 1.57, PLATE),
        (0.88, 1.52, 1.31, INK),
        (1.08, 1.26, 1.14, RED),
        (1.23, 1.08, 0.98, INK),
        (1.41, 0.92, 0.75, AMBER),
        (1.53, 0.75, 0.67, RED),
        (1.63, 0.62, 0.49, GLOW),
        (1.69, 0.39, 0.38, 0xfffef3),
    ] {
        iris.tube(
            [0., 0., depth - 0.15],
            [0., 0., depth],
            outer,
            inner,
            10,
            color,
        );
    }
    for index in 0..8 {
        let angle = index as f32 * TAU / 8.;
        let (sine, cosine) = angle.sin_cos();
        iris.block(
            [1.54 * cosine, 1.54 * sine, 0.86],
            [0.52, 0.42, 0.56],
            [0., 0., angle],
            STEEL,
        );
        iris.block(
            [1.54 * cosine, 1.54 * sine, 1.16],
            [0.38, 0.19, 0.07],
            [0., 0., angle],
            if index % 2 == 0 { GLOW } else { RED },
        );
    }
    iris
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_keeps_a_single_encounter_budget() {
        assert!(door(-1.).count() + door(1.).count() + lock().count() < 2000);
    }
}
