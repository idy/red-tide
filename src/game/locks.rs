use super::*;

pub const RELAY: usize = 6;
pub const SWITCH: usize = 7;
pub const LIFT: f32 = 3.6;
pub const CHANNEL: f32 = 7.2;
const ASCENT: f32 = 1.45;
const RETURN: f32 = 1.24;
const DOCK: f32 = 1.52;
const RAISE: f32 = 1.34;

#[derive(Debug, Default)]
pub struct State {
    pub origin: Vec3,
    pub opened: f32,
    pub passed: usize,
    pub heights: [f32; 2],
    pub riding: Option<usize>,
    pub health: [i32; 2],
    pub window: f32,
    returning: bool,
    timer: f32,
    hit: bool,
}

pub fn chamber(index: usize) -> bool {
    index < FINAL && route::arena(index) && !matches!(index, 10 | 19 | 24)
}

pub fn bars(index: usize) -> usize {
    if index % SECTION == 5 || index >= 2 * SECTION {
        3
    } else {
        2
    }
}

pub fn flank(slot: usize) -> f32 {
    if slot == 0 {
        -1.0
    } else {
        1.0
    }
}

fn layout(game: &mut Game) {
    let city = game.stage == 1;
    let mut stretch = 0.0;
    let mut altitude = 0.0;
    for floor in &mut game.route {
        floor.center.z -= stretch;
        floor.center.y += altitude;
        if !chamber(floor.index) {
            continue;
        }
        let depth = if city {
            10.0 + 8.0 * bars(floor.index) as f32
        } else {
            17.0
        };
        let added = depth - floor.depth;
        stretch += added;
        floor.center.z -= added * 0.5;
        floor.depth = depth;
        if city {
            floor.width = CHANNEL;
            floor.center.x *= 0.55;
        } else {
            floor.width = 12.0;
            altitude += LIFT;
        }
    }
    let floor = game.route[game.deck];
    game.player.pos = floor.center + Vec3::Z * (floor.depth * 0.5 - 3.0);
    game.platforms.clear();
    game.rebuild();
}

#[derive(Clone, Copy)]
pub struct Bar {
    pub pos: Vec3,
    pub high: bool,
    speed: f32,
}

pub fn bar(game: &Game, index: usize) -> Bar {
    let floor = game.floor();
    let high = (index + game.checkpoint + usize::from(game.deck % SECTION == 3)) % 2 == 1;
    let rate = 1.54 + 0.18 * game.checkpoint as f32;
    let (slide, velocity) =
        (game.encounter * rate + index as f32 * 2.4 + game.deck as f32).sin_cos();
    Bar {
        pos: floor.center
            + Vec3::new(
                0.0,
                if high { 1.53 } else { 0.44 },
                floor.depth * 0.5 - 9.0 - 8.0 * index as f32 + 1.12 * slide,
            ),
        high,
        speed: 1.12 * rate * velocity,
    }
}

fn next_bar(game: &Game) -> Option<Bar> {
    (game.locks.passed < bars(game.deck)).then(|| bar(game, game.locks.passed))
}

fn begin_city(game: &mut Game) {
    let floor = game.floor();
    for slot in 0..2 {
        let level = if (slot + game.deck).is_multiple_of(2) {
            2.78
        } else {
            3.54
        };
        let pos = Vec3::new(
            floor.center.x + 2.48 * flank(slot),
            floor.center.y + level,
            floor.front() + 0.63,
        );
        game.spawn_node(RELAY, pos, 18 + 3 * game.checkpoint as i32);
    }
    if bars(game.deck) == 3 {
        let pos = Vec3::new(floor.center.x, floor.center.y + 4.65, floor.front() + 0.63);
        game.spawn_node(RELAY, pos, 18);
    }
    if game.deck != 0 && game.deck % SECTION != 3 {
        game.spawn_runner();
    }
}

fn release(game: &mut Game) {
    game.locked = false;
    game.player.hp = (game.player.hp + 12).min(100);
    game.projectiles.clear();
    game.award(500);
    game.send_courier();
}

fn pump(game: &mut Game) {
    let floor = game.floor();
    if game.locked {
        game.water = Some(floor.center.y - 0.22 + 0.08 * (game.time * 3.2).sin());
        if !game.drones.iter().any(|drone| drone.kind == RELAY) {
            if game.locks.opened == 0.0 {
                let gate = floor.center.with_z(floor.front());
                game.emit(EventKind::Crash, gate + Vec3::Y * 2.5);
                for sign in [-1.0, 1.0] {
                    game.emit(EventKind::Splash, gate + Vec3::X * sign * 2.8);
                }
            }
            game.locks.opened = (game.locks.opened + DT / RAISE).min(1.0);
            if game.locks.opened == 1.0 {
                release(game);
            }
        }
    }
    if game.locks.passed < bars(game.deck) {
        game.open_time = 0.0;
    }
}

fn channel_motion(game: &mut Game, input: Input) {
    let deck = game.deck;
    game.move_player(input);
    if game.deck != deck {
        return;
    }
    let floor = game.floor();
    if game.locked && game.player.pos.z < floor.front() + 4.35 {
        game.player.pos.z = floor.front() + 4.35;
        game.player.vel.z = game.player.vel.z.max(0.0);
    }
    let Some(bar) = next_bar(game) else { return };
    let distance = game.player.pos.z - bar.pos.z;
    let buffer = if bar.high { 1.24 } else { 0.72 };
    if distance < -0.42 {
        game.locks.passed += 1;
        game.locks.hit = false;
        game.emit(EventKind::Splash, bar.pos.with_y(floor.center.y));
        game.award(125);
    } else if distance < buffer {
        let safe = if bar.high {
            game.player.grounded && game.player.duck >= 0.65
        } else {
            game.player.pos.y - floor.center.y > 0.67
        };
        if !safe {
            game.player.pos.z = bar.pos.z + buffer + 0.01;
            game.player.vel.z = game.player.vel.z.max(0.0);
            if !game.locks.hit {
                game.locks.hit = true;
                game.hurt(10, bar.pos);
            }
        }
    }
}

pub fn pad(floor: Platform, slot: usize) -> Vec3 {
    let stagger = match floor.index % SECTION {
        3 => 2.25,
        5 => -2.45,
        _ if floor.index > 0 => 1.55,
        _ => 0.0,
    };
    floor.center
        + Vec3::new(
            flank(slot) * 3.0,
            0.0,
            -0.7 + side(floor.index) * flank(slot) * stagger,
        )
}

pub fn terminal(floor: Platform, slot: usize) -> Vec3 {
    Vec3::new(
        floor.center.x + 3.0 * flank(slot),
        floor.center.y + LIFT + 1.9,
        floor.front() - 2.4,
    )
}

fn lane(game: &Game) -> usize {
    usize::from(game.player.pos.x >= game.locks.origin.x)
}

fn wanted(game: &Game) -> usize {
    let near = lane(game);
    if game.locks.health[near] > 0 {
        near
    } else {
        1 - near
    }
}

fn set_levels(game: &mut Game, heights: [f32; 2]) {
    let current = lane(game);
    if game.player.grounded {
        game.player.pos.y += heights[current] - game.locks.heights[current];
    }
    game.locks.heights = heights;
}

fn close_shield(game: &mut Game, slot: usize) {
    game.drones.retain(|node| node.kind != SWITCH);
    game.locks.returning = true;
    game.locks.timer = 0.0;
    game.locks.window = 0.0;
    game.emit(EventKind::Pulse, terminal(game.floor(), slot));
}

fn polarity(game: &mut Game) {
    let floor = game.floor();
    let Some(active) = game.locks.riding else {
        let slot = wanted(game);
        let plate = pad(floor, slot);
        game.goal = plate;
        if game.player.grounded && game.player.pos.distance_squared(plate) <= 1.42 * 1.42 {
            game.locks.riding = Some(slot);
            game.locks.timer = 0.0;
            game.emit(EventKind::Pulse, plate);
        }
        return;
    };
    let target = terminal(floor, active);
    game.locks.timer += DT;
    if game.locks.window > 0.0 {
        if let Some(node) = game.drones.iter().find(|node| node.kind == SWITCH) {
            game.locks.health[active] = node.hp;
            game.locks.window -= DT;
            if game.locks.window <= 0.0 {
                close_shield(game, active);
            }
        } else {
            game.locks.health[active] = 0;
            game.locks.returning = true;
            game.locks.window = 0.0;
            game.locks.timer = 0.0;
            game.emit(EventKind::Crash, target);
        }
    }
    let elapsed = game.locks.timer;
    let mut heights = [0.0; 2];
    if game.locks.health == [0, 0] {
        let dock = smooth(elapsed / DOCK);
        heights[active] = LIFT;
        heights[1 - active] = LIFT * (2.0 * dock - 1.0);
        game.locks.opened = dock;
        set_levels(game, heights);
        if dock == 1.0 {
            game.route[game.deck].center.y += LIFT;
            game.platforms.clear();
            game.rebuild();
            game.locks.riding = None;
            release(game);
        }
    } else if game.locks.returning {
        game.goal = pad(floor, wanted(game));
        let amount = 1.0 - smooth(elapsed / RETURN);
        heights[active] = LIFT * amount;
        heights[1 - active] = -LIFT * amount;
        set_levels(game, heights);
        if amount == 0.0 {
            game.locks.riding = None;
            game.locks.returning = false;
        }
    } else {
        game.goal = target - Vec3::Y * 1.5;
        let amount = smooth(elapsed / ASCENT);
        heights[active] = LIFT * amount;
        heights[1 - active] = -LIFT * amount;
        set_levels(game, heights);
        if amount == 1.0 && game.locks.window == 0.0 {
            if lane(game) != active {
                close_shield(game, active);
                return;
            }
            game.locks.window = 3.3 - game.checkpoint as f32 * 0.26;
            game.spawn_node(SWITCH, target, game.locks.health[active]);
            game.emit(EventKind::Pulse, target);
        }
    }
}

fn lift_motion(game: &mut Game, input: Input) {
    let slot = lane(game);
    let floor = usize::from(game.deck > 0);
    let base = game.locks.origin;
    let height = base.y + game.locks.heights[slot];
    game.platforms[floor].center.y = height;
    game.move_player(input);
    game.platforms[floor].center.y = base.y;
    let landing = base.y + game.locks.heights[1 - slot];
    if game.player.pos.y + 0.12 < landing && (game.player.pos.x - base.x) * flank(slot) < 0.28 {
        game.player.pos.x = base.x + flank(slot) * 0.28;
        game.player.vel.x = 0.0;
    } else if lane(game) != slot {
        if landing < height - 0.12 {
            game.player.grounded = false;
        } else if game.player.grounded {
            game.player.pos.y = landing;
        }
        if game.locks.window > 0.0 {
            close_shield(game, slot);
        }
    }
}

fn steer(game: &Game, destination: Vec3, focus: Vec3, fire: bool) -> Input {
    let player = game.player;
    let (yaw, pitch) = aim_angles(focus - player.eye());
    let steer = |error: f32| error.signum() * error.abs().min(1.0).sqrt();
    let delta = ((destination - player.pos).with_y(0.0) * 0.72).clamp_length_max(1.0);
    let (sine, cosine) = player.yaw.sin_cos();
    Input {
        forward: (delta.x * sine - delta.z * cosine).clamp(-1.0, 1.0),
        strafe: (delta.x * cosine + delta.z * sine).clamp(-1.0, 1.0),
        turn: steer(angle_delta(yaw, player.yaw) * 2.5),
        look: steer((pitch.clamp(-0.52, 0.78) - player.pitch) * 3.4),
        fire,
        ..Input::default()
    }
}

fn pump_pilot(game: &Game) -> Input {
    let floor = game.floor();
    let goal = floor.center.with_z(floor.front() + 6.0);
    let threat = game
        .drones
        .iter()
        .filter(|unit| unit.pos.z < game.player.pos.z - 0.6)
        .min_by_key(|unit| unit.kind);
    let aim = threat.map_or(floor.center.with_z(floor.front()) + Vec3::Y * 2.0, |unit| {
        unit.pos
    });
    let mut input = steer(game, goal, aim, threat.is_some());
    if let Some(bar) = next_bar(game) {
        let range = game.player.pos.z - bar.pos.z;
        if bar.high {
            input.duck = range < 2.4;
        } else {
            input.jump = game.player.grounded && range < 0.32 * (SPEED + bar.speed);
        }
    }
    input
}

fn lab_pilot(game: &Game) -> Input {
    let floor = game.floor();
    if game.locks.health == [0, 0] {
        return steer(game, game.player.pos, game.goal + Vec3::Y, false);
    }
    let riding = game
        .locks
        .riding
        .filter(|&slot| game.locks.health[slot] > 0);
    let slot = riding.unwrap_or_else(|| wanted(game));
    let destination = pad(floor, slot);
    let target = terminal(floor, slot);
    let mut focus = if riding.is_some() {
        target
    } else {
        (destination - Vec3::Z * 3.5).with_y(floor.center.y + 0.52)
    };
    let mut fire = game.locks.window > 0.0;
    if riding.is_none() {
        if let Some(enemy) = game.drones.first() {
            focus = enemy.pos;
            fire = true;
        }
    }
    let mut input = steer(game, destination, focus, fire);
    if let Some(active) = game.locks.riding {
        let returning = game.locks.health[active] == 0 && game.locks.opened == 0.0;
        input.jump =
            returning && lane(game) == active && game.player.grounded && game.locks.timer > 0.26;
    }
    input
}

impl Episode for State {
    fn begin(game: &mut Game) -> bool {
        if game.time == 0.0 && game.deck < FINAL {
            layout(game);
        }
        game.locks = Self {
            origin: game.floor().center,
            ..Self::default()
        };
        if !chamber(game.deck) {
            return false;
        }
        game.drones.clear();
        game.projectiles.clear();
        if game.stage == 1 {
            begin_city(game);
        } else {
            game.locks.health = [18 + game.checkpoint as i32 * 3; 2];
            game.goal = pad(game.floor(), wanted(game));
            if game.deck > 0 && game.deck % SECTION != 3 {
                game.spawn_drone(Vec3::new(side(game.deck) * 3.6, 3.4, -12.5), 1, 0);
            }
        }
        true
    }

    fn step(game: &mut Game) {
        if !chamber(game.deck) {
            return;
        }
        if game.stage == 1 {
            pump(game);
        } else if game.locked {
            polarity(game);
        }
    }

    fn movement(game: &mut Game, input: Input) -> bool {
        if !chamber(game.deck) {
            return false;
        }
        if game.stage == 1 {
            channel_motion(game, input);
        } else if game.locked {
            lift_motion(game, input);
        } else {
            return false;
        }
        true
    }

    fn direct(game: &mut Game) -> bool {
        chamber(game.deck)
    }

    fn pilot(game: &Game) -> Option<Input> {
        if !chamber(game.deck) || game.phase != Phase::Run {
            return None;
        }
        if game.stage == 1 && (game.locked || next_bar(game).is_some()) {
            return Some(pump_pilot(game));
        }
        if game.locked {
            return Some(lab_pilot(game));
        }
        if let Some(courier) = game.courier {
            if courier.age < 3.0 {
                return Some(steer(
                    game,
                    game.player.pos,
                    courier.pos,
                    courier.age > 0.58,
                ));
            }
        } else if game.bounce.is_some() && game.open_time < 3.0 {
            return Some(steer(game, game.player.pos, game.goal + Vec3::Y, false));
        }
        None
    }

    fn revive(game: &mut Game) {
        if !chamber(game.deck) {
            return;
        }
        if game.stage == 1 {
            if let Some(bar) = next_bar(game) {
                game.player.pos.z = bar.pos.z + 4.5;
            } else {
                game.player.pos.z = game.floor().front() + 6.0;
            }
        } else if game.locked {
            if let Some(slot) = game.locks.riding {
                game.player.pos = pad(game.floor(), slot) + Vec3::Y * game.locks.heights[slot];
            } else {
                game.player.pos = game.floor().center + Vec3::Z * 5.5;
            }
        }
    }

    fn hint(game: &Game) -> Option<(&'static str, &'static str)> {
        if !chamber(game.deck) {
            return None;
        }
        if game.stage == 1 {
            if let Some(bar) = next_bar(game) {
                if game.player.pos.z - bar.pos.z < 5.1 || !game.locked {
                    return Some(if bar.high {
                        ("B  蹲下穿过紫闸", "B  Duck under violet")
                    } else {
                        ("A  跳过红闸", "A  Jump the red bar")
                    });
                }
            }
            if game.locked && game.locks.opened == 0.0 {
                return Some(("击破金色电闸", "Break gold relays"));
            }
        } else if game.locked {
            return Some(if game.locks.window > 0.0 {
                ("射击金色开关", "Shoot the gold switch")
            } else if game.locks.health == [0, 0] {
                ("升降台对接中", "Lifts docking")
            } else if !game.locks.returning
                && game
                    .locks
                    .riding
                    .is_some_and(|slot| game.locks.health[slot] > 0)
            {
                ("升到顶层再射击", "Fire at the top")
            } else if wanted(game) == 0 {
                ("踩左侧粉色板", "Step on pink pad")
            } else {
                ("踩右侧蓝色板", "Step on blue pad")
            });
        }
        None
    }

    fn replace_floor(game: &Game, index: usize) -> bool {
        game.stage == 4 && game.deck == index && chamber(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn advance(game: &mut Game, input: Input, ticks: usize) {
        for _ in 0..ticks {
            game.step(input);
        }
    }

    fn respawn(game: &mut Game) {
        game.player.invulnerable = 0.0;
        game.hurt(100, game.player.pos);
        assert_eq!(game.phase, Phase::Dead);
        game.revive();
        assert_eq!(game.phase, Phase::Run);
    }

    const SHOOT: Input = Input {
        forward: 0.0,
        strafe: 0.0,
        turn: 0.0,
        look: 0.0,
        jump: false,
        duck: false,
        snap: true,
        fire: true,
    };

    #[test]
    fn city_requires_both_clearances_and_all_breakers_after_revive() {
        let mut game = Game::new(1, 0);
        let forward = Input {
            forward: 1.0,
            ..Input::default()
        };
        let initial = bar(&game, 0);
        advance(&mut game, forward, 90);
        assert_ne!(initial.pos, bar(&game, 0).pos);
        assert_eq!(game.locks.passed, 0);
        assert_eq!(game.player.hp, 90);
        game.step(Input {
            jump: true,
            ..forward
        });
        advance(&mut game, forward, 102);
        assert_eq!(game.locks.passed, 1);
        assert!(next_bar(&game).unwrap().high);
        assert!(game.player.pos.z - bar(&game, 1).pos.z >= 1.2);
        advance(
            &mut game,
            Input {
                duck: true,
                ..forward
            },
            76,
        );
        assert_eq!(game.locks.passed, 2);
        assert!(game.locked);
        respawn(&mut game);
        assert_eq!(game.drones.len(), 2);
        for remaining in [1, 0] {
            for _ in 0..80 {
                game.step(SHOOT);
                if game.drones.len() == remaining {
                    break;
                }
            }
            assert_eq!(game.drones.len(), remaining);
            assert!(game.locked);
            if remaining == 1 {
                respawn(&mut game);
                assert_eq!(game.locks.opened, 0.0);
            }
        }
        advance(&mut game, Input::default(), 32);
        assert!((0.3..0.5).contains(&game.locks.opened) && game.locked);
        advance(&mut game, Input::default(), 55);
        assert!(!game.locked && game.courier.is_some());
    }

    #[test]
    fn twin_switches_accept_either_order_after_a_missed_window_and_revive() {
        for first in [0, 1] {
            let mut game = Game::new(4, 0);
            let origin = game.floor().center;
            let health = game.locks.health;
            advance(
                &mut game,
                Input {
                    fire: true,
                    ..Input::default()
                },
                60,
            );
            assert_eq!(game.locks.health, health);
            assert!(game.drones.is_empty());
            let stride = Input {
                strafe: flank(first),
                forward: 1.0,
                ..Input::default()
            };
            advance(&mut game, stride, 34);
            advance(
                &mut game,
                Input {
                    forward: 1.0,
                    ..Input::default()
                },
                23,
            );
            advance(&mut game, Input::default(), 95);
            assert_eq!(game.locks.riding, Some(first));
            assert_eq!(game.locks.heights[first], LIFT);
            assert_eq!(game.locks.heights[1 - first], -LIFT);
            assert_eq!(game.player.pos.y, origin.y + LIFT);
            assert_eq!(game.drones.len(), 1);
            game.step(SHOOT);
            let damaged = game.drones[0].hp;
            assert!(damaged < health[first]);
            advance(&mut game, Input::default(), 201);
            assert!(game.locked && game.drones.is_empty());
            advance(&mut game, Input::default(), 170);
            assert_eq!(game.drones[0].hp, damaged);
            respawn(&mut game);
            assert_eq!(game.player.pos, pad(game.floor(), first) + Vec3::Y * LIFT);
            advance(&mut game, SHOOT, 43);
            assert!(game.locked && game.locks.health[first] == 0);
            advance(&mut game, Input::default(), 77);
            respawn(&mut game);
            advance(
                &mut game,
                Input {
                    strafe: -stride.strafe,
                    ..stride
                },
                34,
            );
            advance(
                &mut game,
                Input {
                    forward: 1.0,
                    ..Input::default()
                },
                23,
            );
            advance(&mut game, Input::default(), 95);
            assert_eq!(game.locks.riding, Some(1 - first));
            assert_eq!(game.drones.len(), 1);
            advance(&mut game, SHOOT, 45);
            assert!(game.locked);
            advance(&mut game, Input::default(), 95);
            assert!(!game.locked);
            assert_eq!(game.floor().center.y, origin.y + LIFT);
            assert!((game.destination().center.y - game.floor().center.y - 0.3).abs() < 0.001);
        }
    }

    #[test]
    fn every_start_reaches_the_boss_and_clears() {
        for stage in [1, 4] {
            for checkpoint in 0..CHECKPOINTS {
                let mut game = Game::new(stage, checkpoint);
                let mut cleared = 0;
                let mut last = game.deck;
                let mut hits = 0;
                for _ in 0..60 * 360 {
                    let input = game.autopilot();
                    game.step(input);
                    if game
                        .events
                        .iter()
                        .any(|event| event.kind == EventKind::Hurt)
                    {
                        hits += 1;
                    }
                    if game.deck != last {
                        if chamber(last) {
                            cleared += 1;
                        }
                        last = game.deck;
                    }
                    if matches!(game.phase, Phase::Dead | Phase::Clear) {
                        break;
                    }
                }
                println!(
                    "stage {stage} from {checkpoint} in {:.1}s, {} kills, {hits} hits",
                    game.time, game.kills
                );
                assert_eq!(
                    game.phase,
                    Phase::Clear,
                    "stage {stage}, checkpoint {checkpoint}, deck {}, {:?} pos {:?}, {:.1}s",
                    game.deck,
                    game.locks,
                    game.player.pos,
                    game.time
                );
                assert_eq!(
                    cleared,
                    (checkpoint * SECTION..FINAL)
                        .filter(|&index| chamber(index))
                        .count()
                );
            }
        }
    }
}
