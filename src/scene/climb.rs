use super::*;
use crate::game::climb::{burners, elevator, flame_height, shaft_top};

const DIRECTIONS: [f32; 2] = [-1., 1.];
const PLUM: u32 = 0x261c39;
const PORCELAIN: u32 = 0xc8d9ef;
const AZURE: u32 = 0x5c76fe;
const GLACIER: u32 = 0x94ffff;
const TANGERINE: u32 = 0xff6a23;

fn strip(geo: &mut Geo, center: Vec3, across: Vec3, along: Vec3, tone: u32) {
    geo.quad(
        (center - across - along).into(),
        (center + across - along).into(),
        (center + across + along).into(),
        (center - across + along).into(),
        tone,
    );
}

fn tread(geo: &mut Geo, center: Vec3, width: f32, depth: f32, tone: u32) {
    strip(
        geo,
        center,
        Vec3::X * width * 0.5,
        Vec3::NEG_Z * depth * 0.5,
        tone,
    );
}

fn chevron(geo: &mut Geo, center: Vec3, span: Vec3, point: Vec3, tone: u32) {
    for sign in DIRECTIONS {
        let leg = span * sign;
        let thickness = point * 0.57;
        geo.quad(
            (center + leg).into(),
            (center + point).into(),
            (center + point - thickness).into(),
            (center + leg - thickness).into(),
            tone,
        );
    }
}

fn carriage() -> Geo {
    let mut geo = Geo::new();
    geo.box3([0., -0.46, 0.], [9.95, 0.85, 9.96], NAVY);
    geo.box3([0., -1.02, 0.], [9.28, 0.45, 8.95], 0x575a89);
    geo.box3([0., -1.32, 0.], [7.54, 0.16, 7.84], AZURE);
    for lane in -1..=1 {
        let track = Vec3::X * (lane as f32 * 3.27);
        for step in -2..=2 {
            let pos = track + Vec3::Z * (step as f32 * 1.94);
            tread(&mut geo, pos, 3.13, 1.88, 0x45517d);
            chevron(
                &mut geo,
                pos + Vec3::Y * 0.01,
                Vec3::X * 0.7,
                Vec3::NEG_Z * 0.28,
                0x8799ba,
            );
            for sign in DIRECTIONS {
                tread(
                    &mut geo,
                    pos + vec3(sign * 1.41, 0.01, 0.),
                    0.07,
                    1.6,
                    0x838db7,
                );
            }
        }
    }
    for sign in DIRECTIONS {
        geo.box3([sign * 4.97, -0.3, 0.], [0.24, 0.7, 9.8], PORCELAIN);
        tread(&mut geo, vec3(0., 0.016, 4.88 * sign), 9.72, 0.13, GLACIER);
        for edge in DIRECTIONS {
            geo.box3(
                [sign * 4.93, -0.38, edge * 3.94],
                [1.04, 1.1, 1.67],
                TANGERINE,
            );
            geo.box3([sign * 5.07, 0.21, edge * 3.94], [0.67, 0.17, 1.14], NAVY);
            tread(
                &mut geo,
                vec3(sign * 5.07, 0.31, edge * 3.94),
                0.31,
                0.82,
                ICE,
            );
        }
        strip(
            &mut geo,
            vec3(0., -0.4, sign * 5.01),
            Vec3::X * 3.8,
            Vec3::Y * 0.08,
            ICE,
        );
    }
    geo
}

fn shaft() -> Geo {
    let mut geo = Geo::new();
    for sign in DIRECTIONS {
        let rail = vec3(sign * 7.45, -17., -3.9);
        geo.box3(rail.into(), [1.42, 57., 1.66], PLUM);
        for depth in [-0.73, 0.73] {
            geo.box3((rail + Vec3::Z * depth).into(), [1.88, 57., 0.42], 0x6375ae);
        }
        geo.box3(
            (rail - Vec3::X * sign * 0.78).into(),
            [0.24, 57., 0.37],
            GLACIER,
        );
        geo.box3([sign * 5.96, -17., -5.85], [0.16, 57., 0.16], 0x384269);
        geo.box3([sign * 7.27, -17., 3.9], [0.48, 57., 0.4], PLUM);
        for tier in 0..5 {
            let height = 8. - 12. * tier as f32;
            let mast = rail.with_y(height);
            geo.box3(mast.into(), [2.24, 2.42, 2.05], 0xabbfe3);
            strip(
                &mut geo,
                mast + Vec3::Z * 1.05,
                Vec3::X,
                Vec3::Y * 0.92,
                TANGERINE,
            );
            let panel = vec3(sign * 6.12, height, -6.13);
            geo.block(
                panel.into(),
                [4.56, 1.35, 0.93],
                [0., -sign * 0.69, 0.],
                0x6469ac,
            );
            let tangent = vec3(1., 0., sign * 0.81);
            strip(
                &mut geo,
                panel + Vec3::Z * 0.64,
                tangent * 1.56,
                Vec3::Y * 0.11,
                ICE,
            );
            geo.box3([sign * 7.47, height, 0.], [0.84, 0.73, 8.42], 0x515790);
            for level in 0..3 {
                let mark = mast + vec3(-1.37 * sign, 2.8 + 3. * level as f32, 0.);
                strip(&mut geo, mark, Vec3::Z * 0.7 * sign, Vec3::Y * 0.31, AZURE);
                chevron(
                    &mut geo,
                    mark + Vec3::Z,
                    Vec3::X * 0.73,
                    Vec3::Y * 0.58,
                    GLACIER,
                );
            }
        }
    }
    for tier in 0..5 {
        let height = 8. - 12. * tier as f32;
        geo.box3([0., height, -7.57], [8.84, 0.92, 0.87], 0x34305d);
        strip(
            &mut geo,
            vec3(0., height + 0.33, -7.1),
            Vec3::X * 4.4,
            Vec3::Y * 0.095,
            0xbfbfff,
        );
        for step in -4..=4 {
            strip(
                &mut geo,
                vec3(step as f32 * 0.92, height - 0.12, -7.1),
                Vec3::X * 0.32,
                vec3(0.12, 0.19, 0.),
                if step == 0 { GLACIER } else { TANGERINE },
            );
        }
    }
    geo
}

fn lane_mark(safe: bool) -> Geo {
    let mut geo = Geo::new();
    let (base, edge, accent) = if safe {
        (0x087680, ICE, GLACIER)
    } else {
        (0x891933, 0xff3826, 0xff7430)
    };
    tread(&mut geo, Vec3::Y * 0.025, 3.12, 9.66, base);
    for sign in DIRECTIONS {
        tread(&mut geo, vec3(1.46 * sign, 0.04, 0.), 0.14, 9.63, edge);
        for step in -4..=4 {
            strip(
                &mut geo,
                vec3(sign * 1.15, 0.055, step as f32),
                Vec3::X * 0.21,
                vec3(sign * 0.12, 0., -0.28),
                edge,
            );
        }
    }
    for step in -1..=1 {
        let center = vec3(0., 0.06, step as f32 * 3.1);
        if safe {
            for offset in [-0.48, 0.32] {
                chevron(
                    &mut geo,
                    center + Vec3::Z * offset,
                    Vec3::X * 0.91,
                    Vec3::NEG_Z * 0.54,
                    accent,
                );
            }
        } else {
            for sign in DIRECTIONS {
                strip(
                    &mut geo,
                    center,
                    vec3(0.16, 0., sign * 0.14),
                    vec3(sign * 0.73, 0., -0.83),
                    accent,
                );
            }
        }
    }
    let beacon = vec3(0., 1.31, -5.51);
    if safe {
        for offset in [-0.22, 0.18] {
            chevron(
                &mut geo,
                beacon + Vec3::Y * offset,
                Vec3::X * 0.67,
                Vec3::Y * -0.46,
                ICE,
            );
        }
    } else {
        strip(&mut geo, beacon, Vec3::X * 0.14, Vec3::Y * 0.42, GOLD);
        strip(
            &mut geo,
            beacon - Vec3::Y * 0.67,
            Vec3::X * 0.14,
            Vec3::Y * 0.13,
            GOLD,
        );
    }
    geo
}

fn markers(safe: i32) -> Geo {
    let mut geo = Geo::new();
    for lane in -1..=1 {
        geo.attach(
            &lane_mark(lane == safe),
            Mat4::from_translation(Vec3::X * (lane as f32 * 10. / 3.)),
        );
    }
    geo
}

fn debris() -> Geo {
    let mut geo = Geo::new();
    let rim = |index: usize| {
        let sector = index % 7;
        let (sine, cosine) = (sector as f32 * TAU / 7.).sin_cos();
        let radius = [1.25, 1.04, 1.17, 1.08, 1.21, 1.15, 1.02][sector];
        vec3(
            sine,
            if sector.is_multiple_of(2) {
                0.07
            } else {
                -0.12
            },
            cosine,
        ) * radius
    };
    let pole = vec3(0.19, 1.22, -0.21);
    for tooth in 0..7 {
        let near = rim(tooth);
        let far = rim(tooth + 1);
        let lower = |point: Vec3| point * 0.68 - pole * 0.59;
        let upper = |point: Vec3| point * 0.72 + pole * 0.65;
        let shell = if tooth % 2 == 0 { 0x5b2839 } else { 0x361e38 };
        geo.quad(
            near.into(),
            far.into(),
            upper(far).into(),
            upper(near).into(),
            shell,
        );
        geo.tri(upper(near).into(), upper(far).into(), pole.into(), 0x832e32);
        geo.quad(
            near.into(),
            lower(near).into(),
            lower(far).into(),
            far.into(),
            FIRE,
        );
        geo.tri(
            lower(near).into(),
            lower(far).into(),
            (-pole * 0.89).into(),
            0xfff67a,
        );
        let edge = (near + far) * 0.5;
        let chip = edge * 1.08 - pole * 0.28;
        geo.tri(
            (near * 1.02).into(),
            chip.into(),
            (far * 1.02).into(),
            TANGERINE,
        );
        geo.tri(
            chip.into(),
            (near * 1.02).into(),
            lower(near).into(),
            0xffdf21,
        );
        let tip = edge + pole * (1.65 + edge.z * 0.73);
        geo.tri(near.into(), far.into(), tip.into(), TANGERINE);
        geo.tri(
            chip.into(),
            (edge + (far - near) * 0.36).into(),
            (edge + pole * 1.17).into(),
            GOLD,
        );
        let shard = near * 1.16 + pole * (1.21 + edge.x * 0.68);
        geo.tri(
            shard.into(),
            (shard + pole * 0.71).into(),
            (shard + (far - near) * 0.27).into(),
            PAPER,
        );
    }
    geo
}

struct Lift {
    floor: Mesh,
    mast: Mesh,
    markings: [Mesh; 3],
    scrap: Mesh,
}

impl Lift {
    unsafe fn new() -> Self {
        Self {
            floor: Mesh::new(carriage()),
            mast: Mesh::new(shaft()),
            markings: [-1, 0, 1].map(|lane| Mesh::new(markers(lane))),
            scrap: Mesh::new(debris()),
        }
    }

    unsafe fn draw(&self, light: &mut Lighting, view: &View, game: &Game) {
        for floor in &game.platforms {
            if !elevator(floor.index)
                || (game.climb.fall.is_some() && floor.index > game.deck + 2)
                || !view.visible(floor.center, 9.)
            {
                continue;
            }
            let shape = Mat4::from_scale(vec3(floor.width / 10., 1., floor.depth / 10.));
            let base = view.clip * Mat4::from_translation(floor.center) * shape;
            light.draw(&self.floor, base, 0., 0., Layer::Scene);
            if (game.deck..=game.deck + 1).contains(&floor.index) {
                let top = shaft_top(game, floor.index);
                light.draw(
                    &self.mast,
                    view.clip * Mat4::from_translation(top),
                    0.,
                    0.,
                    Layer::Scene,
                );
            }
            if floor.index != game.deck {
                continue;
            }
            let Some(progress) = game.climb.fall else {
                continue;
            };
            let height = 1.02 + 5.95 * (1. - progress);
            let warning = 0.19 * progress.powi(3);
            light.draw(
                &self.markings[(game.climb.safe + 1) as usize],
                base,
                0.,
                warning,
                Layer::Scene,
            );
            for lane in -1..=1 {
                if lane == game.climb.safe {
                    continue;
                }
                for row in -1..=1 {
                    let pos = floor.center
                        + vec3(
                            floor.width * lane as f32 / 3.,
                            height,
                            floor.depth * row as f32 * 0.347,
                        );
                    let distance = (pos - game.player.pos).with_y(0.).length_squared();
                    if distance < 5.3 || !view.visible(pos, 2.) {
                        continue;
                    }
                    let yaw = progress * 1.85 + lane as f32 * 1.38 + row as f32 * 1.79;
                    let rock = transform(pos, yaw, floor.width * 0.105)
                        * Mat4::from_rotation_z(0.34 * (yaw * 1.7).sin());
                    light.draw(&self.scrap, view.clip * rock, yaw, warning, Layer::Scene);
                }
            }
        }
    }
}

fn burner(high: bool) -> Geo {
    let mut geo = Geo::new();
    let level = flame_height(high);
    let accent = if high { 0xe564ff } else { GOLD };
    for sign in DIRECTIONS {
        let edge = vec3(sign * 4.97, 0., 0.);
        geo.box3((edge - Vec3::Y * 0.65).into(), [1.74, 1.48, 2.35], 0x24142d);
        geo.box3((edge + Vec3::Y * 0.82).into(), [1.13, 3.78, 1.32], 0x682537);
        geo.box3((edge + Vec3::Y * 1.83).into(), [1.64, 1.3, 1.62], 0xbb4033);
        geo.box3((edge + Vec3::Y * 2.59).into(), [1.85, 0.44, 1.8], 0x342540);
        geo.box3((edge + Vec3::Y * 2.77).into(), [1.44, 0.24, 1.4], 0x9c5c60);
        let barrel = edge.with_y(level);
        let axis = Vec3::X * -sign;
        geo.tube(
            (barrel - axis * 0.87).into(),
            (barrel + axis * 0.72).into(),
            0.74,
            0.58,
            8,
            0x251631,
        );
        geo.tube(
            (barrel + axis * 0.63).into(),
            (barrel + axis * 0.96).into(),
            0.49,
            0.51,
            8,
            0xbd6941,
        );
        geo.tube(
            (barrel + axis * 0.85).into(),
            (barrel + axis * 0.98).into(),
            0.37,
            0.4,
            8,
            PLUM,
        );
        for facing in DIRECTIONS {
            let label = edge + vec3(0., 1.72, facing * 0.94);
            strip(&mut geo, label, Vec3::X * 0.66, Vec3::Y * 0.77, NAVY);
            strip(
                &mut geo,
                label + vec3(0., 0.89, 0.),
                Vec3::X * 0.72,
                Vec3::Y * 0.095,
                accent,
            );
            for offset in [-0.24, 0.24] {
                chevron(
                    &mut geo,
                    label + vec3(0., offset, facing * 0.03),
                    Vec3::X * 0.54,
                    Vec3::Y * if high { -0.38 } else { 0.38 },
                    accent,
                );
            }
            strip(
                &mut geo,
                label + vec3(0., -1.17, facing * 0.03),
                Vec3::X * 0.33,
                Vec3::Y * 0.08,
                TANGERINE,
            );
            for slit in -2..=2 {
                strip(
                    &mut geo,
                    label + vec3(slit as f32 * 0.17, -1.42, 0.),
                    vec3(0.054, 0., 0.),
                    vec3(0.07, 0.1, 0.),
                    NAVY,
                );
            }
        }
        for depth in [-2.28, 2.28] {
            let plate = vec3(sign * 3.18, 0.04, depth);
            tread(&mut geo, plate, 1.16, 2.75, PLUM);
            for slot in -3..=3 {
                strip(
                    &mut geo,
                    plate + vec3(0., 0.01, slot as f32 * 0.36),
                    Vec3::X * 0.44,
                    vec3(0.1, 0., -0.08),
                    0xac463a,
                );
            }
        }
    }
    tread(&mut geo, Vec3::Y * 0.06, 8., 1.16, 0x241227);
    for sign in DIRECTIONS {
        tread(&mut geo, vec3(0., 0.08, sign * 0.53), 8., 0.08, accent);
    }
    for step in -6..=6 {
        strip(
            &mut geo,
            vec3(step as f32 * 0.59, 0.07, 0.),
            Vec3::X * 0.13,
            vec3(0.21, 0., -0.36),
            0x864047,
        );
    }
    geo
}

fn igniter(high: bool) -> Geo {
    let mut geo = Geo::new();
    let tone = if high { 0x76f7ff } else { 0xffc123 };
    for step in 0..15 {
        let pos = Vec3::X * ((step as f32 + 0.5) / 15.);
        strip(&mut geo, pos, Vec3::X * 0.019, Vec3::Y * 0.036, tone);
        strip(&mut geo, pos, Vec3::X * 0.019, Vec3::Z * 0.036, tone);
    }
    geo
}

fn flame(high: bool, frame: usize) -> Geo {
    let mut geo = Geo::new();
    let [root, tip, middle, light] = if high {
        [0x7761ff, 0xf169ff, 0x43eeff, 0xc6ffff]
    } else {
        [0xff4509, 0xff9d08, 0xffcc15, 0xffff96]
    };
    geo.tube([0.; 3], [0.98, 0., 0.], 0.23, 0.135, 7, light);
    geo.tube([0.96, 0., 0.], [1., 0., 0.], 0.15, 0., 6, middle);
    for step in 0..14 {
        let phase = step as f32 * 2.22 - frame as f32 * 2.094;
        let start = step as f32 * 0.062;
        let center = Vec3::X * start;
        let size = 0.27 + 0.065 * phase.sin();
        let reach = (0.148 + 0.041 * (phase * 1.2).cos()).min(1. - start);
        let crest = center
            + vec3(
                reach * (0.67 + phase.sin() * 0.21),
                0.69 + 0.25 * phase.cos(),
                phase.sin() * 0.17,
            );
        let heel = center + vec3(0., 0.06, 0.);
        let curl = heel + vec3(reach * 0.57, size * 1.28, 0.);
        for sign in DIRECTIONS {
            let flank = heel + vec3(0.036, 0.04, size * sign);
            let end = center + vec3(reach, 0.04, 0.);
            geo.tri(flank.into(), end.into(), crest.into(), root);
            geo.tri(flank.into(), curl.into(), crest.into(), tip);
            geo.tri(flank.into(), heel.into(), curl.into(), middle);
        }
        for side in 0..6 {
            let rim = |index: usize| {
                let (sine, cosine) = (index as f32 * TAU / 6. + phase * 0.15).sin_cos();
                center + vec3(0., size * sine, size * cosine)
            };
            let first = rim(side);
            let next = rim(side + 1);
            let peak = center + vec3(reach, 0.03, 0.) + ((first + next) * 0.5 - center) * 0.9;
            let tone = if (step + side + frame).is_multiple_of(3) {
                root
            } else {
                middle
            };
            geo.tri(first.into(), next.into(), peak.into(), tone);
        }
        let spark = crest + vec3(-0.062, 0.11 + phase.sin() * 0.14, 0.);
        geo.tri(
            spark.into(),
            (spark + vec3(0.028, 0.14, 0.)).into(),
            (spark - vec3(0.014, 0.11, 0.)).into(),
            if step % 2 == 0 { light } else { tip },
        );
    }
    geo
}

struct Furnace {
    machine: [Mesh; 2],
    warning: [Mesh; 2],
    fire: [[Mesh; 3]; 2],
}

impl Furnace {
    unsafe fn new() -> Self {
        Self {
            machine: [false, true].map(|high| Mesh::new(burner(high))),
            warning: [false, true].map(|high| Mesh::new(igniter(high))),
            fire: [false, true]
                .map(|high| std::array::from_fn(|frame| Mesh::new(flame(high, frame)))),
        }
    }

    unsafe fn draw(&self, light: &mut Lighting, view: &View, game: &Game) {
        let next = game
            .platforms
            .iter()
            .find(|floor| floor.index == game.deck + 1);
        let previews = next.copied().into_iter().flat_map(burners);
        for (row, jet) in game.climb.jets.iter().copied().chain(previews).enumerate() {
            let center =
                jet.pos + vec3(jet.direction * jet.span * 0.5, -flame_height(jet.high), 0.);
            if !view.visible(center, 7.) {
                continue;
            }
            let index = usize::from(jet.high);
            let casing =
                Mat4::from_translation(center) * Mat4::from_scale(vec3(jet.span / 8., 1., 1.));
            let heat = if row < game.climb.jets.len() {
                jet.heat()
            } else {
                0.
            };
            light.draw(
                &self.machine[index],
                view.clip * casing,
                0.,
                0.08 * heat,
                Layer::Scene,
            );
            if heat <= 0. {
                continue;
            }
            let outlet = view.clip * Mat4::from_translation(jet.pos);
            let reach = jet.reach();
            if reach < jet.span {
                let gauge = outlet * Mat4::from_scale(vec3(jet.span * jet.direction, heat, heat));
                light.draw(&self.warning[index], gauge, 0., heat * 0.41, Layer::Scene);
            }
            if reach > 0.01 {
                let frame = (game.time * 14.) as usize % 3;
                let flicker = (game.time * 26. + jet.pos.z).sin();
                let blaze =
                    outlet * Mat4::from_scale(vec3(reach * jet.direction, 1. + flicker * 0.11, 1.));
                light.draw(
                    &self.fire[index][frame],
                    blaze,
                    0.,
                    0.06 + flicker * 0.04,
                    Layer::Backdrop,
                );
            }
        }
    }
}

pub(super) struct Art {
    lift: Option<Lift>,
    furnace: Option<Furnace>,
}

impl Art {
    pub(super) unsafe fn new(stage: usize) -> Self {
        Self {
            lift: (stage == 2).then(|| Lift::new()),
            furnace: (stage == 5).then(|| Furnace::new()),
        }
    }

    pub(super) unsafe fn draw(
        &self,
        light: &mut Lighting,
        view: &View,
        game: &Game,
        _motion: &Motion,
    ) {
        if let Some(lift) = &self.lift {
            lift.draw(light, view, game);
        }
        if let Some(furnace) = &self.furnace {
            furnace.draw(light, view, game);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handheld_hazard_budget() {
        let lift = carriage().count() * 4
            + shaft().count() * 2
            + markers(0).count()
            + debris().count() * 6;
        let forge =
            burner(false).count() * 5 + (igniter(true).count() + flame(true, 0).count()) * 3;
        println!("Lift {lift} triangles, foundry {forge} triangles");
        assert!(lift < 3800 && forge < 3800, "lift {lift}, furnace {forge}");
    }
}
