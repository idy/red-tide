use super::*;

pub const DART: usize = 11;
pub const BULB: usize = 12;
const HEARTBEAT: f32 = std::f32::consts::TAU / 2.35;
const REGROW: f32 = 1.65;
const REPAIR: [f32; 3] = [7., 6., 5.];

#[derive(Clone, Copy, Debug, Default)]
pub struct Bud {
    pub pos: Vec3,
    pub live: bool,
    pub swelling: f32,
    pub growth: f32,
    next: f32,
    sprouts: usize,
}

#[derive(Debug, Default)]
pub struct State {
    pub buds: [Bud; 2],
    pub closed: bool,
    seals: usize,
    pulse: usize,
}

impl State {
    pub fn bulb(game: &Game, slot: usize) -> Option<&Drone> {
        game.drones
            .iter()
            .find(|unit| Self::matches_slot(unit, slot))
    }

    fn matches_slot(unit: &Drone, slot: usize) -> bool {
        unit.kind == BULB && unit.seed as usize == slot
    }

    pub fn boss_hint(&self) -> Option<(&'static str, &'static str)> {
        self.closed
            .then_some(("打断两根触须", "BREAK BOTH FEELERS"))
    }

    fn shape_route(game: &mut Game) {
        const BANKS: [[f32; SECTION]; 4] = [
            [0., -4.6, -5.4, 0.2, 5.2, 2.7, -2.8],
            [0., 5.1, 1.0, -4.6, 0.6, 5.3, 4.2],
            [0., -5.2, -0.7, 4.9, 2.3, -3.1, 2.2],
            [0., 2.5, -2.2, -5.3, -0.8, 4.9, 0.2],
        ];
        for floor in &mut game.route[..FINAL] {
            let section = floor.index / SECTION;
            let step = floor.index % SECTION;
            floor.center.x = BANKS[section][step];
            if step != 0 {
                floor.center.y = [0., 0.62, 1.24, 0.45, -0.5, -0.94, -0.3][step] * side(section);
            }
        }
        game.rebuild();
    }

    fn position(game: &Game, slot: usize) -> Vec3 {
        let flank = side(slot + game.deck);
        if let Some(boss) = game.boss {
            let toward = (game.player.pos - boss.pos).with_y(0.).normalize_or_zero();
            let stretch = (game.phase_time * 1.95 + flank).sin();
            let (span, height) = match game.bloom.seals {
                1 => (5.8, 2.75 + stretch * 0.82),
                2 => (6.6 + 0.73 * stretch, 0.52 + stretch),
                _ => (6.1 + stretch * 0.53, 1.7 + flank * 1.08 + stretch),
            };
            return boss.pos
                + toward.cross(Vec3::Y) * flank * span
                + toward * 1.65
                + Vec3::Y * height;
        }
        let clock = game.encounter * 1.35 + flank * 1.4;
        let (across, height, depth) = match game.deck % SECTION {
            0 if game.deck == 0 => (2.4, 4.36, 11.7),
            0 => (3.65, 2.75 + 0.55 * flank, 12.8),
            3 => (2.9 + 1.7 * clock.sin(), 3.3 + 1.65 * clock.cos(), 14.4),
            _ => (
                4.2 + 0.6 * clock.sin(),
                3.2 + flank * 1.25,
                12. + flank * 1.8,
            ),
        };
        game.floor().center + Vec3::new(flank * across, height + clock.sin() * 0.32, -depth)
    }

    fn sprout(game: &mut Game, slot: usize) {
        let pos = Self::position(game, slot);
        let bud = &mut game.bloom.buds[slot];
        let fresh = bud.sprouts == 0;
        bud.sprouts += 1;
        bud.live = true;
        bud.growth = 1.;
        bud.pos = pos;
        bud.next = game.time
            + if game.deck == 0 {
                0.31
            } else if fresh {
                0.46 + slot as f32 * 0.87
            } else {
                0.65
            };
        let hp = if game.bloom.closed {
            if fresh {
                22 + 4 * game.bloom.seals as i32
            } else {
                12
            }
        } else if fresh {
            45 + game.checkpoint as i32 * 5
        } else {
            24
        };
        game.spawn_node(BULB, pos, hp);
        game.drones.last_mut().unwrap().seed = slot as f32;
    }

    fn hatch(game: &mut Game, slot: usize) {
        let bud = game.bloom.buds[slot];
        let available =
            4usize.saturating_sub(game.drones.iter().filter(|unit| unit.kind != BULB).count());
        let count = if game.bloom.closed { 1 } else { 2 };
        for index in 0..available.min(count) {
            game.drones.push(Drone {
                pos: bud.pos,
                home: bud.pos,
                kind: DART,
                hp: 11 + game.checkpoint as i32,
                seed: side(index + slot) * (1. + slot as f32 * 0.45),
                cooldown: 1.7 + index as f32 * 0.68,
                ..Drone::default()
            });
        }
        if available > 0 {
            game.emit(EventKind::Splash, bud.pos);
        }
        game.bloom.buds[slot].next = game.time
            + if game.bloom.closed {
                HEARTBEAT * 2.
            } else {
                HEARTBEAT
            };
    }

    fn tend(game: &mut Game) {
        let shield = game.bloom.closed;
        let grow_time = if shield {
            REPAIR[game.bloom.seals - 1]
        } else {
            REGROW
        };
        for slot in 0..2 {
            let pos = Self::position(game, slot);
            let bud = &mut game.bloom.buds[slot];
            bud.pos = pos;
            if bud.live {
                if let Some(unit) = game
                    .drones
                    .iter_mut()
                    .find(|unit| Self::matches_slot(unit, slot))
                {
                    unit.pos = pos;
                    bud.swelling = smooth(1. - (bud.next - game.time) / 0.65);
                    if game.time >= bud.next {
                        Self::hatch(game, slot);
                    }
                } else {
                    bud.live = false;
                    bud.swelling = 0.;
                    bud.growth = 0.;
                    let regrows = match game.deck % SECTION {
                        _ if shield => bud.sprouts <= 2,
                        3 => slot == 0 && bud.sprouts == 1,
                        5 => bud.sprouts == 1,
                        _ => false,
                    };
                    bud.next = if regrows { game.time + grow_time } else { 0. };
                }
            } else if bud.next > 0. {
                bud.growth = smooth(1. - (bud.next - game.time) / grow_time);
                if game.time >= bud.next {
                    Self::sprout(game, slot);
                    game.emit(EventKind::Splash, pos);
                }
            }
        }
    }

    fn darts(game: &mut Game) {
        let center = game.floor().center;
        let eye = game.player.eye();
        let view = game.player.forward();
        for dart in game.drones.iter_mut().filter(|unit| unit.kind == DART) {
            let age = dart.age;
            let wing = dart.seed.signum();
            let clock = age * 2.4 + dart.seed.abs() * 3.8;
            let strike = clock.sin().powi(5);
            let arc = Vec3::new(wing * (3.2 + strike), 2.1 + wing, 2.6);
            let intercept = Vec3::new(
                game.player.pos.x + wing * (1.6 + 3.9 * clock.sin()),
                center.y + 3.2 + wing * clock.cos() * 1.34,
                game.player.pos.z - 10.7 + 3.8 * strike,
            );
            let emergence = dart.home + arc * smooth(age / 0.63);
            dart.pos = emergence.lerp(intercept, smooth((age - 0.32) / 0.99));
            let offset = dart.pos - eye;
            if offset.normalize_or_zero().dot(view) < 0.86 || offset.length_squared() < 20. {
                dart.cooldown = dart.cooldown.max(0.95);
            }
            dart.cooldown -= DT;
            dart.charge = (1. - dart.cooldown / 0.85).clamp(0., 1.);
            if dart.cooldown > 0.4 {
                dart.aim = game.player.pos + Vec3::Y * 1.05;
            }
            if dart.cooldown <= 0. {
                game.projectiles.push(Projectile {
                    pos: dart.pos,
                    vel: (dart.aim - dart.pos).normalize_or_zero() * 13.2,
                    radius: 0.21,
                });
                game.events.push(Event {
                    kind: EventKind::EnemyShot,
                    pos: dart.pos,
                });
                dart.cooldown = HEARTBEAT + 0.66;
            }
        }
    }

    fn contraction(game: &mut Game) {
        let beat = game.bloom.pulse + game.checkpoint + game.deck % SECTION;
        game.bloom.pulse += 1;
        game.next_attack += HEARTBEAT;
        if beat % 3 == 2 {
            game.passage_attack();
            return;
        }
        let high = beat % 3 == 1;
        let speed = 13.5;
        let eta = 1.26;
        let floor = game.floor();
        let pos = Vec3::new(
            floor.center.x,
            floor.center.y + if high { 1.46 } else { 0.42 },
            game.player.pos.z - speed * eta,
        );
        game.waves.push(Wave {
            pos,
            speed,
            high,
            width: floor.width + 3.,
            eta,
            passed: false,
        });
        game.emit(EventKind::Wave, pos);
    }

    fn eye(game: &mut Game) {
        let boss = game.boss.unwrap();
        let seals = game.bloom.seals;
        if !game.bloom.closed && seals < 3 && boss.hp * 4 <= boss.max_hp * (3 - seals as i32) {
            game.bloom.closed = true;
            game.bloom.seals += 1;
            game.bloom.buds = [Bud::default(); 2];
            for slot in 0..2 {
                Self::sprout(game, slot);
            }
            game.emit(EventKind::Splash, boss.pos);
        }
        if game.bloom.closed {
            if game.drones.iter().any(|unit| unit.kind == BULB) {
                Self::tend(game);
            } else {
                game.bloom.closed = false;
                game.bloom.buds = [Bud::default(); 2];
                game.emit(EventKind::Crash, boss.pos);
            }
            game.boss.as_mut().unwrap().exposed = !game.bloom.closed;
        }
    }
}

impl Episode for State {
    fn begin(game: &mut Game) -> bool {
        game.bloom = Self::default();
        if game.time == 0. {
            Self::shape_route(game);
        }
        if game.deck == FINAL || !route::arena(game.deck) {
            return false;
        }
        let phase = game.time + game.deck as f32 * 1.7 / 2.35;
        game.next_attack = 0.55 + (-phase - 0.55).rem_euclid(HEARTBEAT);
        Self::sprout(game, 0);
        if game.deck != 0 {
            Self::sprout(game, 1);
        }
        game.spawn_runner();
        game.send_courier();
        true
    }

    fn step(game: &mut Game) {
        if game.phase == Phase::Boss {
            Self::eye(game);
        } else if game.phase == Phase::Run && game.locked {
            Self::tend(game);
            if game.encounter >= game.next_attack {
                Self::contraction(game);
            }
        }
        if game.locked {
            Self::darts(game);
        }
    }

    fn direct(game: &mut Game) -> bool {
        if game.phase != Phase::Run || !route::arena(game.deck) {
            return false;
        }
        if game.locked
            && game.drones.is_empty()
            && game
                .bloom
                .buds
                .iter()
                .all(|bud| !bud.live && bud.next == 0.)
        {
            game.locked = false;
            game.courier = None;
            game.projectiles.clear();
            game.waves.clear();
            game.stripes.clear();
            game.player.hp = (game.player.hp + 12).min(100);
        }
        true
    }

    fn shielded(game: &Game) -> bool {
        game.bloom.closed
    }

    fn revive(game: &mut Game) {
        for unit in &mut game.drones {
            unit.cooldown = unit.cooldown.max(1.1);
        }
    }

    fn hint(game: &Game) -> Option<(&'static str, &'static str)> {
        if game.phase == Phase::Boss {
            return game.bloom.boss_hint();
        }
        if game.phase != Phase::Run || !game.locked {
            return None;
        }
        if game.bloom.buds.iter().any(|bud| !bud.live && bud.next > 0.) {
            Some(("虫巢正在再生", "NEST REGROWING"))
        } else if game.bloom.buds.iter().any(|bud| bud.live) {
            Some(("击破发光虫巢", "BURST THE GLOWING NEST"))
        } else {
            Some(("消灭幼虫", "CLEAR THE BROOD"))
        }
    }

    fn replace_floor(_game: &Game, _index: usize) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(game: &Game, kind: usize) -> usize {
        game.drones.iter().filter(|unit| unit.kind == kind).count()
    }

    #[test]
    fn births_start_at_the_nest_and_stop_when_it_bursts() {
        let mut game = Game::new(7, 0);
        let mut births = 0;
        let mut nest_gone = false;
        let mut fired = false;
        let mut pulses = 0;
        for tick in 0..900 {
            let input = if tick < 190 {
                Input::default()
            } else {
                Input {
                    fire: true,
                    snap: tick % 8 == 0,
                    ..game.autopilot()
                }
            };
            game.step(input);
            if game
                .events
                .iter()
                .any(|event| event.kind == EventKind::Wave)
            {
                pulses += 1;
                assert!(game.floor().width < 8.3);
            }
            for dart in game.drones.iter().filter(|unit| unit.kind == DART) {
                if dart.age == DT {
                    assert!(!nest_gone);
                    assert_eq!(dart.pos, State::bulb(&game, 0).unwrap().pos);
                    births += 1;
                }
                if dart.age > 1. {
                    assert!(dart.pos.distance(dart.home) > 0.1);
                }
                fired |= game
                    .events
                    .iter()
                    .any(|event| event.kind == EventKind::EnemyShot && event.pos == dart.pos);
            }
            nest_gone |= count(&game, BULB) == 0;
            assert!(game.drones.len() <= 6);
            if !game.locked {
                break;
            }
        }
        assert!(births >= 3 && fired && pulses > 0);
        assert!(nest_gone && !game.locked && game.drones.is_empty());
        for _ in 0..180 {
            game.step(Input::default());
            assert_eq!(count(&game, DART), 0);
        }
    }

    #[test]
    fn both_blisters_grow_back_before_the_last_crossing() {
        let mut game = Game::new(7, 0);
        let mut growing = [false; 2];
        let mut regrown = [false; 2];
        for _ in 0..60 * 65 {
            game.step(game.autopilot());
            assert_eq!(count(&game, 4), 0);
            if game.deck == 5 {
                for (slot, bud) in game.bloom.buds.iter().enumerate() {
                    if !bud.live && bud.growth > 0. {
                        growing[slot] = true;
                        assert!(game.locked);
                        assert!(State::bulb(&game, slot).is_none());
                    }
                    if bud.live && growing[slot] && State::bulb(&game, slot).is_some() {
                        regrown[slot] = true;
                    }
                }
            }
            if game.checkpoint == 1 {
                break;
            }
        }
        assert_eq!(regrown, [true; 2]);
        assert_eq!(game.checkpoint, 1);
    }

    #[test]
    fn a_surviving_feeler_repairs_its_partner_and_keeps_the_eye_closed() {
        let mut game = Game::new(7, CHECKPOINTS - 1);
        for _ in 0..60 * 45 {
            game.step(game.autopilot());
            if game.shielded() && count(&game, BULB) == 1 {
                break;
            }
        }
        let before = game.boss.unwrap().hp;
        assert_eq!(count(&game, BULB), 1);
        for _ in 0..60 * 8 {
            game.step(Input {
                fire: false,
                ..game.autopilot()
            });
            let boss = game.boss.unwrap();
            assert!(game.shielded() && !boss.exposed && game.hint().is_some());
            assert_eq!(boss.hp, before);
            if count(&game, BULB) == 2 {
                break;
            }
        }
        assert_eq!(count(&game, BULB), 2);
        for _ in 0..60 * 20 {
            game.step(game.autopilot());
            if game.boss.unwrap().hp < before {
                break;
            }
        }
        assert!(!game.shielded() && game.boss.unwrap().hp < before);
    }

    #[test]
    fn every_checkpoint_reaches_all_three_shield_breaks_on_controller_input() {
        for checkpoint in 0..CHECKPOINTS {
            let mut game = Game::new(7, checkpoint);
            let mut opened = 0;
            for _ in 0..60 * 360 {
                let guarded = game.shielded();
                let health = game.boss.map(|boss| boss.hp);
                game.step(game.autopilot());
                if game.shielded() {
                    assert!(!game.boss.unwrap().exposed);
                    assert_eq!(health, game.boss.map(|boss| boss.hp));
                } else if guarded {
                    assert!(game.boss.unwrap().exposed);
                    assert_eq!(count(&game, BULB), 0);
                    opened += 1;
                }
                assert!(!game
                    .events
                    .iter()
                    .any(|event| event.kind == EventKind::Breach));
                if matches!(game.phase, Phase::Clear | Phase::Dead) {
                    break;
                }
            }
            assert_eq!(opened, 3, "checkpoint {checkpoint}");
            assert_eq!(game.phase, Phase::Clear);
        }
    }
}
