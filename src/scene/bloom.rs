use super::*;
use crate::game::bloom::{State, DART};

const INK: u32 = 0x120d31;
const VIOLET: u32 = 0x512383;
const PLUM: u32 = 0x8b246d;
const BERRY: u32 = 0xee2363;
const CORAL: u32 = 0xff6149;
const HONEY: u32 = 0xffe838;
const BONE: u32 = 0xffffc5;
const JADE: u32 = 0x068995;
const REEF: u32 = 0x24fdee;
const FLANKS: [f32; 2] = [-1., 1.];
const FRAMES: usize = 8;

fn facet(geo: &mut Geo, points: [Vec3; 3], color: u32) {
    let [first, second, third] = points.map(|point| point.to_array());
    geo.tri(first, second, third, color);
}

fn panel(geo: &mut Geo, points: [Vec3; 4], color: u32) {
    let [first, second, third, fourth] = points.map(|point| point.to_array());
    geo.quad(first, second, third, fourth, color);
}

fn vane(geo: &mut Geo, base: Vec3, joint: Vec3, tip: Vec3, span: Vec3, tones: [u32; 2]) {
    for (sign, color) in FLANKS.into_iter().zip(tones) {
        let edge = joint + sign * span;
        let crest = joint + (tip - base).cross(span).normalize_or_zero() * span.length() * 0.52;
        facet(geo, [base, edge, crest], color);
        facet(geo, [crest, edge, tip], color);
    }
}

fn segment(geo: &mut Geo, from: Vec3, to: Vec3, thick: f32, thin: f32, color: u32) {
    geo.tube(from.into(), to.into(), thick, thin, 3, color);
}

fn raft(heart: bool, phase: usize) -> Geo {
    let mut geo = Geo::new();
    let tone = if heart { 0x342052 } else { 0x142955 };
    let sap = if heart { 0x1f90be } else { 0x0bc3ad };
    for sign in FLANKS {
        let point = |across, height, depth| vec3(across * sign, height, depth);
        for row in 0..4 {
            let depth = row as f32 * 3. - 6.;
            let bright = (row + phase).is_multiple_of(4);
            let vein = if bright { REEF } else { sap };
            let leaf = |across, height, offset| point(across, height, depth + offset);
            let near = leaf(5., 0., 3.);
            let far = leaf(5., 0., 0.);
            let ridge = leaf(4.3, 0., 1.24);
            let split = leaf(1.65, 0., 0.74);
            let spine = leaf(0., 0., 0.);
            let back = leaf(0., 0., 3.);
            let fin = leaf(5.34, -0.68, 1.74);
            let root = leaf(2.6, -2.15, 1.3);
            let notch = leaf(3.1, -1.54, 0.);
            let spine_tip = leaf(4.5, -3.4, 2.7);
            panel(&mut geo, [back, near, ridge, split], tone);
            facet(&mut geo, [back, split, spine], 0x262145);
            panel(&mut geo, [spine, split, ridge, far], 0x243e65);
            facet(&mut geo, [far, ridge, near], 0x135c78);
            facet(&mut geo, [near, fin, far], sap);
            facet(&mut geo, [far, fin, root], VIOLET);
            facet(&mut geo, [fin, near, root], INK);
            facet(&mut geo, [root, far, notch], 0x30204e);
            facet(&mut geo, [root, leaf(3.1, -1.54, 3.), near], 0x30204e);
            facet(&mut geo, [root, fin, spine_tip], JADE);
            facet(&mut geo, [fin, spine_tip, leaf(4.94, -1.5, 2.4)], sap);
            let raised = Vec3::Y * 0.019;
            let start = spine + raised;
            let elbow = split + raised;
            facet(&mut geo, [start, start + Vec3::Z * 0.39, elbow], vein);
            panel(
                &mut geo,
                [
                    elbow,
                    leaf(2.75, 0.02, 1.11),
                    leaf(4.8, 0.02, 0.14),
                    leaf(2.68, 0.02, 0.88),
                ],
                vein,
            );
            facet(
                &mut geo,
                [elbow, leaf(2.48, 0.02, 1.19), leaf(3.88, 0.02, 2.69)],
                if bright { 0x21dca2 } else { 0x347097 },
            );
            let seed = leaf(2.74, 0.026, 0.94);
            let bulb = if bright { 0xdbff88 } else { 0x0baccf };
            panel(
                &mut geo,
                [
                    seed - Vec3::X * 0.33,
                    seed + Vec3::Z * 0.15,
                    seed + Vec3::X * 0.34,
                    seed - Vec3::Z * 0.14,
                ],
                bulb,
            );
            facet(
                &mut geo,
                [
                    leaf(2.87, 0.022, 1.06),
                    leaf(4.61, 0.022, 1.49),
                    leaf(4.14, 0.022, 1.18),
                ],
                sap,
            );
            facet(
                &mut geo,
                [
                    leaf(0., 0.022, 1.73),
                    leaf(0., 0.022, 2.78),
                    leaf(0.18, 0.022, 2.49),
                ],
                vein,
            );
            panel(
                &mut geo,
                [
                    far + raised,
                    leaf(4.63, 0.019, 1.35),
                    near + raised,
                    leaf(4.87, 0.019, 1.35),
                ],
                vein,
            );
            if row == usize::from(sign > 0.) * 2 + 1 {
                let height = if heart { 2.8 } else { 1.7 };
                let tip = leaf(5.96, height, -0.28);
                let bend = leaf(6.7, height * 0.62, 1.65);
                segment(&mut geo, fin, bend, 0.4, 0.18, 0x156a87);
                segment(&mut geo, bend, tip, 0.2, 0.07, sap);
                geo.ell(tip.into(), [0.25, 0.42, 0.25], 5, 2, REEF);
                for ray in 0..5 {
                    let angle = TAU * ray as f32 / 5.;
                    let radial = vec3(angle.cos(), 0., angle.sin());
                    let shoulder = tip + radial * 0.45 - Vec3::Y * 0.18;
                    let blade = tip + radial * 0.84 + Vec3::Y * 0.46;
                    vane(
                        &mut geo,
                        tip - Vec3::Y * 0.62,
                        shoulder,
                        blade,
                        radial.cross(Vec3::Y) * 0.28,
                        [0x4dc2ef, 0x464fb3],
                    );
                }
                for strand in 0..3 {
                    let across = strand as f32 * 0.62;
                    vane(
                        &mut geo,
                        fin,
                        leaf(5.86 + across, 0.26, 1.24),
                        leaf(6.88 + across, 1.57 - across, -0.64 + across * 2.),
                        vec3(0., 0.11, 0.44),
                        [JADE, if strand == 0 { REEF } else { sap }],
                    );
                }
            }
        }
        for end in FLANKS {
            let corner = point(5., 0., end * 6.);
            let edge = point(0., 0., end * 6.);
            let underside = point(3.1, -1.54, end * 6.);
            let keel = point(0., -2.23, end * 4.95);
            facet(&mut geo, [edge, keel, underside], INK);
            facet(&mut geo, [edge, underside, corner], 0x32235c);
            let lip = point(2.48, 0.03, end * 5.75);
            facet(
                &mut geo,
                [edge + Vec3::Y * 0.03, lip, corner + Vec3::Y * 0.03],
                REEF,
            );
            facet(&mut geo, [edge, point(0., -0.65, end * 5.91), corner], JADE);
            facet(
                &mut geo,
                [edge, corner, point(2.6, -0.34, end * 5.96)],
                REEF,
            );
        }
    }
    geo
}

fn moth(kind: usize, wing: f32) -> Geo {
    let mut geo = Geo::new();
    let (wingtip, membrane, fringe, span) = match kind {
        0 => (HONEY, CORAL, BERRY, 1.19),
        1 => (REEF, 0x326be2, 0x7631ad, 1.4),
        2 => (0xd5ff4e, 0x24b787, 0x075e7c, 1.18),
        _ => (0xfdff92, 0xff9028, BERRY, 1.06),
    };
    geo.ell([0., 0., -0.08], [0.48, 0.48, 0.73], 7, 3, INK);
    geo.ell([0., 0.09, 0.17], [0.41, 0.42, 0.5], 6, 3, fringe);
    let fang = if kind == 2 { 0.82 } else { 0.55 };
    for sign in FLANKS {
        let body = |across, height, depth| vec3(sign * across, height, depth);
        let joint = body(0.27, 0.14, -0.16);
        let blade = |reach: f32, lift, offset| {
            joint + Quat::from_rotation_z(sign * wing * 0.63) * body(reach * span, lift, offset)
        };
        let peak = blade(0.65, 0.41, 0.29);
        let tip = match kind {
            1 => blade(1.18, 0.27, -0.94),
            2 => blade(0.86, 0.83, -0.16),
            _ => blade(1.18, 0.57, 0.01),
        };
        let edge = blade(0.89, 0.1, -0.57);
        let fold = blade(0.54, -0.03, -0.11);
        let curl = blade(if kind == 2 { 1.28 } else { 0.71 }, -0.27, -0.99);
        facet(&mut geo, [joint, tip, peak], wingtip);
        facet(&mut geo, [joint, peak, fold], fringe);
        facet(&mut geo, [fold, peak, tip], membrane);
        facet(&mut geo, [fold, tip, edge], fringe);
        facet(&mut geo, [joint, fold, curl], membrane);
        facet(&mut geo, [fold, edge, curl], wingtip);
        facet(&mut geo, [peak, joint, blade(0.72, 0.54, 0.13)], wingtip);
        vane(
            &mut geo,
            joint,
            blade(0.64, -0.21, -0.32),
            blade(1., -0.66, -0.57),
            Vec3::Y * 0.14,
            [membrane, wingtip],
        );
        let spot = blade(0.67, 0.24, 0.14);
        geo.ell(spot.into(), [0.105, 0.117, 0.09], 4, 2, wingtip);
        geo.ell(
            body(0.2, 0.12, 0.57).into(),
            [0.19, 0.22, 0.14],
            5,
            2,
            HONEY,
        );
        geo.ell(
            body(0.17, 0.1, 0.695).into(),
            [0.061, 0.14, 0.042],
            4,
            2,
            INK,
        );
        vane(
            &mut geo,
            body(0.31, -0.08, 0.34),
            body(0.4, -0.27, 0.68),
            body(0.1, -fang, 0.82),
            Vec3::X * 0.125,
            [CORAL, BONE],
        );
        vane(
            &mut geo,
            body(0.17, 0.3, 0.38),
            body(0.48, 0.61, 0.07),
            body(0.74, 0.76, -0.41),
            Vec3::Y * 0.08,
            [fringe, wingtip],
        );
        vane(
            &mut geo,
            body(0.18, -0.25, -0.21),
            body(0.42, -0.48, -0.6),
            body(0.73, -0.84 + 0.18 * wing, -1.42),
            Vec3::X * 0.139,
            [fringe, wingtip],
        );
    }
    geo
}

fn crawler(stride: f32) -> Geo {
    let mut geo = Geo::new();
    let lift = 0.08 * (2. * stride).cos();
    geo.ell([0., -0.27 + lift, -0.27], [0.72, 0.55, 0.96], 7, 3, INK);
    geo.ell([0., -0.03 + lift, -0.39], [0.67, 0.49, 0.92], 7, 3, BERRY);
    geo.ell([0., -0.04 + lift, 0.39], [0.54, 0.49, 0.51], 6, 3, 0x44134a);
    for sign in FLANKS {
        let body = |across, height, depth| vec3(sign * across, height + lift, depth);
        for pair in 0..3 {
            let depth = (pair as f32 - 1.) * 0.66;
            let angle = stride + PI * pair as f32;
            let sweep = sign * angle.sin();
            let root = body(0.42, -0.36, depth - 0.21);
            let elbow = body(
                1.38 - pair as f32 * 0.31,
                0.16 - 0.18 * pair as f32 + 0.16 * sweep,
                depth - 0.24,
            );
            let toe = body(
                1.63 - 0.4 * pair as f32,
                -1.18 - lift + (sign * angle.cos()).max(0.) * 0.41,
                depth + 0.45 * sweep,
            );
            segment(
                &mut geo,
                root,
                elbow,
                0.14,
                0.21,
                if pair == 1 { CORAL } else { BERRY },
            );
            segment(
                &mut geo,
                elbow,
                toe,
                0.19,
                0.,
                [0xff8b46, PLUM, CORAL][pair],
            );
            facet(
                &mut geo,
                [elbow, toe, elbow + body(0.13, 0.08, 0.16)],
                HONEY,
            );
        }
        vane(
            &mut geo,
            body(0.12, 0.24, 0.27),
            body(0.37, 0.51, -0.34),
            body(0.36, 0.83, -1.19),
            Vec3::X * 0.24,
            [HONEY, CORAL],
        );
        vane(
            &mut geo,
            body(0.4, -0.12, 0.52),
            body(0.68, -0.4, 0.87),
            body(0.16, -0.74, 1.06),
            Vec3::X * 0.19,
            [HONEY, BONE],
        );
        geo.ell(
            body(0.24, 0.04, 0.75).into(),
            [0.22, 0.26, 0.18],
            6,
            3,
            HONEY,
        );
        geo.ell(
            body(0.21, 0.05, 0.901).into(),
            [0.081, 0.18, 0.04],
            4,
            2,
            INK,
        );
        geo.ell(
            body(0.19, 0.16, 0.93).into(),
            [0.05, 0.06, 0.04],
            4,
            2,
            BONE,
        );
    }
    geo
}

fn nest(openness: f32, rooted: bool) -> Geo {
    let mut geo = Geo::new();
    if rooted {
        let stem = [
            vec3(1.24, -9., -2.5),
            vec3(0.32, -4.1, -1.1),
            vec3(-0.62, -2.3, -0.78),
            vec3(0., -0.1, -0.68),
        ];
        for joint in 0..3 {
            segment(&mut geo, stem[joint], stem[joint + 1], 0.48, 0.29, VIOLET);
            let vein = Vec3::Z * 0.31;
            segment(
                &mut geo,
                stem[joint] + vein,
                stem[joint + 1] + vein,
                0.11,
                0.09,
                BERRY,
            );
        }
        for sign in FLANKS {
            vane(
                &mut geo,
                stem[2],
                vec3(0.86 * sign, -2.3, -0.3),
                vec3(1.66 * sign, -1.61, -1.2),
                Vec3::Y * 0.27,
                [PLUM, CORAL],
            );
        }
    }
    geo.ell([0., 0., -0.32], [1.17, 1.27, 1.], 8, 3, INK);
    for petal in 0..8 {
        let axis = Quat::from_rotation_z(TAU * petal as f32 / 8.);
        let ray = |across, reach, depth| axis * vec3(across, reach, depth);
        let long = if petal % 2 == 0 { 0.47 } else { 0. };
        let root = ray(0., 0.39, -0.88);
        let outer = ray(-0.12, 1.13, 0.16);
        let tip = ray(-0.41, 1.39 + long + openness * 0.67, 0.87 - openness * 1.14);
        let rib = ray(0., 0.94, 0.54);
        vane(&mut geo, root, outer, tip, ray(0.52, 0., 0.), [PLUM, BERRY]);
        facet(&mut geo, [rib, ray(-0.46, 1., 0.17), tip], CORAL);
        facet(&mut geo, [rib, tip, ray(0.4, 1., 0.19)], BERRY);
        let vein = ray(-0.29, 1.16, 0.63);
        facet(
            &mut geo,
            [rib, tip + Vec3::Z * 0.035, vein],
            if rooted { 0xffb747 } else { REEF },
        );
        if petal % 2 == 1 {
            let egg = ray(0.34, 1.3 + openness * 0.24, 0.38);
            segment(&mut geo, root, egg, 0.26, 0.09, PLUM);
            geo.ell(
                egg.into(),
                [0.22, 0.22, 0.2],
                5,
                2,
                if rooted { 0xff8e3b } else { JADE },
            );
            geo.ell(
                (egg + Vec3::Z * 0.14).into(),
                [0.1, 0.12, 0.11],
                4,
                2,
                if rooted { HONEY } else { REEF },
            );
        }
        let fang = ray(0., 0.62 + openness * 0.25, 0.88);
        facet(&mut geo, [rib, ray(0.32, 0.8, 0.37), fang], BONE);
        facet(&mut geo, [rib, fang, ray(-0.21, 0.84, 0.38)], HONEY);
    }
    let radius = 0.62 + 0.17 * openness;
    geo.ell([0., 0., 0.48], [radius, radius, 0.62], 8, 4, 0xff7d08);
    geo.ell(
        [0., 0., 0.85],
        [radius * 0.76, radius * 0.76, 0.34],
        7,
        3,
        HONEY,
    );
    geo.ell([-0.11, 0.13, 1.08], [0.21, 0.31, 0.16], 6, 2, BONE);
    geo
}

fn eyelid() -> Geo {
    let mut geo = Geo::new();
    for half in FLANKS {
        let shell = |index: usize, lift: f32, depth: f32| {
            let across = index as f32 / 5. - 1.;
            let curve = 1. - across.abs().powf(1.4);
            vec3(
                across * 5.34,
                half * lift * curve - 0.62 * curve,
                depth * curve + 0.84,
            )
        };
        for step in 0..10 {
            let upper = if half > 0. { 3.89 } else { 2.47 };
            let point =
                |index, height: f32| shell(index, height * upper, (1. - height * height) * 1.22);
            let lip = point(step, 0.);
            let next = point(step + 1, 0.);
            let edge = point(step, 0.41);
            let crest = point(step + 1, 0.41);
            let outer = point(step, 1.);
            let end = point(step + 1, 1.);
            facet(&mut geo, [outer, edge, crest], VIOLET);
            facet(&mut geo, [outer, crest, end], PLUM);
            facet(&mut geo, [lip, next, edge], INK);
            facet(&mut geo, [edge, next, crest], 0x28204c);
            let raised = Vec3::Z * 0.06;
            panel(
                &mut geo,
                [
                    lip + raised,
                    next + raised,
                    point(step + 1, 0.047) + raised,
                    point(step, 0.047) + raised,
                ],
                REEF,
            );
            facet(
                &mut geo,
                [
                    edge + raised,
                    outer + raised,
                    point(step + 1, 0.78) + raised,
                ],
                BERRY,
            );
        }
    }
    geo
}

fn feeler() -> Geo {
    let mut geo = Geo::new();
    let joints = [
        Vec3::ZERO,
        vec3(0., 1.32, 1.73),
        vec3(0., 1.12, 4.),
        Vec3::Z * 6.,
    ];
    for index in 0..3 {
        let start = joints[index];
        let end = joints[index + 1];
        segment(&mut geo, start, end, 0.41, 0.25, PLUM);
        segment(
            &mut geo,
            start + Vec3::Y * 0.3,
            end + Vec3::Y * 0.24,
            0.11,
            0.09,
            REEF,
        );
        segment(&mut geo, end, end + vec3(0., 0.78, 0.51), 0.23, 0., CORAL);
    }
    geo
}

fn spores() -> Geo {
    let mut geo = Geo::new();
    for index in 0..48 {
        let center = vec3(
            FLANKS[index % 2] * (3.35 + (index * 31 % 47) as f32 * 0.16),
            (index * 7 % 23) as f32 * 0.41 - 1.8,
            (index * 19 % 53) as f32 * 0.72 - 25.,
        );
        let color = [REEF, 0x92ffa8, 0xe4a3ff][index % 3];
        geo.ell(center.into(), [0.07, 0.12, 0.07], 3, 2, color);
    }
    geo
}

pub(super) struct Art {
    rafts: [[Mesh; 4]; 2],
    nests: [[Mesh; 5]; 2],
    moths: Box<[[Mesh; FRAMES]; 4]>,
    crawlers: [Mesh; FRAMES],
    lid: Mesh,
    tendril: Mesh,
    spores: Mesh,
}

fn cycle(frame: usize) -> f32 {
    TAU * frame as f32 / FRAMES as f32
}

impl Art {
    pub(super) unsafe fn new(_stage: usize) -> Self {
        use std::array::from_fn;
        Self {
            rafts: from_fn(|kind| from_fn(|phase| Mesh::new(raft(kind == 1, phase)))),
            nests: from_fn(|kind| from_fn(|pose| Mesh::new(nest(pose as f32 * 0.25, kind == 0)))),
            moths: Box::new(from_fn(|kind| {
                from_fn(|pose| Mesh::new(moth(kind, cycle(pose).sin())))
            })),
            crawlers: from_fn(|pose| Mesh::new(crawler(cycle(pose)))),
            lid: Mesh::new(eyelid()),
            tendril: Mesh::new(feeler()),
            spores: Mesh::new(spores()),
        }
    }

    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        _motion: &Motion,
    ) {
        let start = light.cost;
        let eye = game.player.eye();
        for floor in &game.platforms {
            if !floor.active || !view.visible(floor.center, floor.depth.max(floor.width) * 0.71) {
                continue;
            }
            let beat = game.time * 2.35 + floor.index as f32 * 1.7;
            let phase = (beat * 4. / TAU) as usize % 4;
            let pulse = beat.cos().max(0.).powi(3);
            let matrix = Mat4::from_scale_rotation_translation(
                vec3(floor.width * 0.1, 1. + pulse * 0.12, floor.depth / 12.),
                Quat::IDENTITY,
                floor.center,
            );
            let heart = usize::from(matches!(floor.index % 7, 0 | 3 | 5));
            light.draw(
                &self.rafts[heart][phase],
                view.clip * matrix,
                0.,
                pulse * 0.06,
                Layer::Scene,
            );
        }
        if game.phase == Phase::Clear {
            return;
        }
        if let Some(boss) = game.boss.filter(|_| game.bloom.closed) {
            let delta = eye - boss.pos;
            let yaw = delta.x.atan2(delta.z);
            let tilt = Mat4::from_rotation_z((game.time * 1.85).sin() * 0.055);
            light.draw(
                &self.lid,
                view.clip * transform(boss.pos, yaw, 1.) * tilt,
                yaw,
                0.,
                Layer::Scene,
            );
        }
        for (slot, bud) in game.bloom.buds.iter().enumerate() {
            if bud.growth <= 0. || !view.visible(bud.pos, 3.) {
                continue;
            }
            let unit = State::bulb(game, slot);
            if bud.live && unit.is_none() {
                continue;
            }
            let mut position = bud.pos;
            if let Some(boss) = game.boss {
                position = boss.pos.lerp(position, 0.44 + 0.56 * bud.growth);
                let branch = position - boss.pos;
                let matrix = Mat4::from_scale_rotation_translation(
                    vec3(1., 1., branch.length() / 6.),
                    Quat::from_rotation_arc(Vec3::Z, branch.normalize_or_zero()),
                    boss.pos,
                );
                light.draw(&self.tendril, view.clip * matrix, 0., 0., Layer::Scene);
            } else {
                position.y -= (1. - bud.growth) * 1.8;
            }
            let delta = eye - position;
            let yaw = delta.x.atan2(delta.z);
            let pulse = (game.time * 5.2 + position.x).sin();
            let size = (0.35 + bud.growth * 0.65) * (1. + 0.065 * pulse + 0.19 * bud.swelling);
            let pose = (bud.swelling * 4.).round() as usize;
            let flash = unit.map_or(0., |unit| unit.flash.powi(3) * 0.7);
            let shell = &self.nests[usize::from(game.bloom.closed)][pose];
            light.draw(
                shell,
                view.clip * transform(position, yaw, size),
                yaw,
                flash,
                Layer::Scene,
            );
        }
        for unit in &game.drones {
            if !view.visible(unit.pos, 2.) {
                continue;
            }
            let (mesh, yaw, size, roll) = match unit.kind {
                3 => {
                    let frame = (unit.gait * FRAMES as f32 / TAU) as usize % FRAMES;
                    (&self.crawlers[frame], unit.heading, 1., 0.)
                }
                0..=2 | DART => {
                    let delta = eye - unit.pos;
                    let kind = unit.kind.min(3);
                    let frame = (unit.age * (31. + 2. * kind as f32)) as usize % FRAMES;
                    let size = if unit.kind == DART {
                        (0.28 + unit.age * 2.6).min(1.)
                    } else {
                        1.1
                    };
                    let bank = (unit.age * 4.8 + unit.pos.x * 0.36).sin() * 0.33;
                    (&self.moths[kind][frame], delta.x.atan2(delta.z), size, bank)
                }
                _ => continue,
            };
            let pose = transform(unit.pos, yaw, size) * Mat4::from_rotation_z(roll);
            light.draw(
                mesh,
                view.clip * pose,
                yaw,
                unit.flash.powi(3) * 0.7,
                Layer::Scene,
            );
        }
        if light.cost.draws - start.draws < 12
            && light.cost.tris - start.tris + self.spores.triangles <= 3800
        {
            let center = game.platforms[usize::from(game.deck > 0)].center;
            let drift = vec3(
                (1.2 * game.time).cos(),
                (game.time * 0.8).sin(),
                (0.9 * game.time).sin(),
            );
            let matrix = transform(center + drift, drift.y * 0.08, 1.);
            light.draw(&self.spores, view.clip * matrix, 0., 0., Layer::Scene);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn densest_nursery_and_guarded_eye_fit_the_triangle_budget() {
        let deck = (0..4)
            .flat_map(|phase| [raft(true, phase).count(), raft(false, phase).count()])
            .max()
            .unwrap();
        let flyer = (0..FRAMES)
            .flat_map(|pose| (0..4).map(move |kind| moth(kind, cycle(pose).sin()).count()))
            .max()
            .unwrap();
        let runner = (0..FRAMES)
            .map(|pose| crawler(cycle(pose)).count())
            .max()
            .unwrap();
        let bud = |rooted| {
            (0..5)
                .map(|pose| nest(pose as f32 * 0.25, rooted).count())
                .max()
                .unwrap()
        };
        let brood = 3 * flyer + runner.max(flyer);
        let nursery = 6 * deck + 2 * bud(true) + brood;
        let boss = 2 * deck
            + eyelid().count()
            + 2 * (feeler().count() + bud(false))
            + 4 * flyer
            + spores().count();
        assert!(
            nursery <= 3800 && boss <= 3800,
            "nursery {nursery}, boss {boss}"
        );
    }
}
