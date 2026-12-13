use super::*;

const MINE: usize = 3;
const FLEET: usize = 6;
const LEAD: usize = 9;
pub const PATROL: usize = 10;
pub const BLADE: f32 = 2.65;
pub const PRESS_WIDTH: f32 = 6.4;
pub const PRESS_DEPTH: f32 = 3.3;
pub const BEAM_WIDTH: f32 = 1.8;
const LOCK: f32 = 1.12;
const SWEEP: f32 = 1.08;

#[derive(Debug, Default)]
pub struct State {
    pub ploughs: [Option<Plough>; 2],
    pub patrol: Option<Patrol>,
    shove: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct Plough {
    pub kind: usize,
    pub pos: Vec3,
    pub passed: bool,
    lane: f32,
    travel: f32,
    speed: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Patrol {
    pub pos: Vec3,
    pub bank: f32,
    pub target: f32,
    pub direction: f32,
    clock: f32,
}

impl Patrol {
    pub fn locked(self) -> bool {
        self.clock >= 0.
    }
    pub fn firing(self) -> bool {
        self.clock >= LOCK
    }
}

#[derive(Clone, Copy)]
pub struct Press {
    pub pos: Vec3,
    pub side: f32,
    pub clearance: f32,
    pub phase: f32,
}

pub fn cargo(index: usize) -> bool {
    index < FINAL && !matches!(index % SECTION, 2 | 5)
}

pub fn presses(game: &Game, floor: Platform) -> impl Iterator<Item = Press> {
    let elapsed = if game.deck == floor.index {
        game.encounter
    } else {
        0.
    };
    let count = match floor.index % SECTION {
        3 => 2,
        _ if cargo(floor.index) => 1,
        _ => 0,
    };
    (0..count).map(move |slot| {
        let flank = side(floor.index + slot);
        let offset = if count == 1 { 0. } else { side(slot) * 9.5 };
        let cycle = 3.55 - (floor.index / SECTION) as f32 * 0.14;
        let delay = [1.65, 2.2, 0., 1.35, 1.88, 0., 1.16][floor.index % SECTION];
        let phase = (elapsed - delay - slot as f32 * 2.13 + 1.).rem_euclid(cycle);
        let drop = smooth((phase - 0.74) / 0.26) - smooth((phase - 1.88) / 0.67);
        Press {
            pos: floor.center + Vec3::new(flank * 1.95, 0., offset),
            side: flank,
            clearance: 0.05 + 4.35 * (1. - drop),
            phase,
        }
    })
}

fn layout(game: &mut Game) {
    let mut front = 0.;
    for deck in &mut game.route {
        let section = deck.index / SECTION;
        let slot = deck.index % SECTION;
        let fleet = game.stage == FLEET;
        if deck.index < FINAL {
            deck.depth = [37., 34., 24., 48., 39., 12., 32.][slot];
            if cargo(deck.index) {
                deck.width = 10.3;
            }
            if fleet {
                deck.center.y = [0., 0.85, 0.35, -0.7, 0.2, 0., -0.8][slot];
            } else {
                deck.center.x = [0., 7.4, -0.4, -7.4, 0., 7.4, 0.][slot] * side(section);
            }
        }
        let gap = if fleet {
            [6.7, 6.25, 7.15, 7.4, 6.55, 6.95, 7.55][slot] + 0.19 * section as f32
        } else {
            1.9 + 0.22 * section as f32
        };
        if deck.index > 0 {
            deck.center.z = front - gap - deck.depth * 0.5;
        }
        front = deck.front();
    }
    game.rebuild();
    let floor = game.floor();
    game.player.pos = floor.center + Vec3::Z * (floor.depth * 0.5 - 3.);
}

fn sailing(game: &mut Game) {
    for deck in &mut game.route[game.deck.saturating_sub(1)..=(game.deck + 4).min(FINAL)] {
        if cargo(deck.index) {
            let route = [0., 4.4, -1.3, -4.9, 1.2, 4., -1.85][deck.index % SECTION];
            let swell = game.time * 0.74 + deck.index as f32 * 2.46;
            deck.center.x = route * side(deck.index / SECTION) + 2.15 * swell.sin();
        }
    }
    game.rebuild();
    game.wind = Vec3::new(
        2.15 * (game.time * 0.84).sin(),
        0.,
        -6.7 - 0.65 * game.time.sin(),
    );
}

fn dispatch(game: &mut Game) {
    let floor = game.floor();
    let pair = matches!(game.deck % SECTION, 0 | 3 | 4);
    let flank = side(game.deck);
    for slot in 0..if pair { 2 } else { 1 } {
        let lane = flank * side(slot) * if slot == 0 { 1.45 } else { 2.15 };
        let travel = if slot == 0 {
            floor.depth * 0.5 - 20.5
        } else {
            -floor.depth * 0.5 + 3.8
        };
        let pos = floor.center + Vec3::new(lane, 1.85, travel);
        let kind = LEAD + slot;
        game.spawn_node(kind, pos, 23 + game.checkpoint as i32 * 3);
        game.convoy.ploughs[slot] = Some(Plough {
            kind,
            pos,
            passed: false,
            lane,
            travel,
            speed: 4.15 + 0.48 * game.checkpoint as f32 + slot as f32 * 0.66,
        });
    }
}

fn advance(game: &mut Game) {
    let floor = game.floor();
    for slot in 0..2 {
        let Some(mut unit) = game.convoy.ploughs[slot] else {
            continue;
        };
        let previous = unit.pos;
        unit.travel += unit.speed * DT;
        unit.pos = floor.center + Vec3::new(unit.lane, 1.85, unit.travel);
        if !unit.passed {
            let Some(node) = game.drones.iter_mut().find(|node| node.kind == unit.kind) else {
                game.emit(EventKind::Crash, previous);
                game.convoy.ploughs[slot] = None;
                continue;
            };
            node.pos = unit.pos;
            let delta = game.player.pos - unit.pos;
            if delta.z <= 1.55 {
                game.drones.retain(|node| node.kind != unit.kind);
                unit.passed = true;
                if delta.x.abs() < BLADE + 0.15 && game.player.invulnerable <= 0. {
                    let push = -unit.lane.signum();
                    let distance = (BLADE + 0.63 - delta.x * push).max(1.5);
                    game.convoy.shove = Vec3::new(push * distance * 8., 0., 17.);
                    game.hurt(22, unit.pos);
                    game.emit(EventKind::Crash, unit.pos);
                } else {
                    game.award(125);
                }
            }
        }
        game.convoy.ploughs[slot] = (unit.travel < floor.depth * 0.5 + 4.).then_some(unit);
    }
}

fn flight_path(game: &Game, lateral: f32) -> Vec3 {
    let floor = game.floor();
    let lead = if game.deck % SECTION == 3 { 9.5 } else { 0. };
    let approach = game.player.pos.z - floor.center.z + lead;
    let height = 3.22 + 1.76 * smooth((10. - approach) / 9.);
    floor.center
        + Vec3::new(
            lateral,
            height + 0.38 * (game.encounter * 2.6).sin(),
            (approach - 14.).min(-5.7) - lead + 1.25 * (game.encounter * 1.8).sin(),
        )
}

fn launch(game: &mut Game) {
    let direction = side(game.deck);
    let pos = flight_path(game, -direction * 8.5);
    game.spawn_node(PATROL, pos, 38 + game.checkpoint as i32 * 4);
    game.convoy.patrol = Some(Patrol {
        pos,
        bank: direction * 0.38,
        target: 0.,
        direction,
        clock: -1.35,
    });
}

fn sortie(game: &mut Game) {
    let Some(mut craft) = game.convoy.patrol else {
        return;
    };
    let floor = game.floor();
    let Some(index) = game.drones.iter().position(|node| node.kind == PATROL) else {
        game.convoy.patrol = None;
        game.emit(EventKind::Crash, craft.pos);
        return;
    };
    let before = craft.clock;
    craft.clock += DT;
    let lock = before < 0. && craft.locked();
    let fire = before < LOCK && craft.firing();
    if lock {
        craft.target = (game.player.pos.x - floor.center.x).clamp(-1.85, 1.85);
        craft.direction = if craft.target.abs() > 1.2 {
            craft.target.signum()
        } else {
            craft.direction
        };
    }
    let across = craft.pos.x - floor.center.x;
    let target = if craft.locked() {
        craft.target + craft.direction * (smooth((craft.clock - LOCK) / SWEEP) * 4.8 - 2.4)
    } else {
        (game.player.pos.x - floor.center.x) - craft.direction * 2.4
    };
    let drift = (target - across).clamp(-DT * 7.5, DT * 7.5);
    craft.bank += (-drift * 3. - craft.bank) * 0.13;
    craft.pos = flight_path(game, across + drift);
    let node = &mut game.drones[index];
    node.pos = craft.pos;
    node.charge = (craft.clock / LOCK).clamp(0., 1.);
    if lock {
        game.emit(EventKind::Warning, craft.pos);
    }
    if fire {
        game.emit(EventKind::EnemyShot, craft.pos);
    }
    if craft.firing()
        && (game.player.pos.x - craft.pos.x).abs() < BEAM_WIDTH * 0.5
        && game.player.pos.z > floor.front()
    {
        game.hurt(18, craft.pos);
    }
    if craft.clock >= LOCK + SWEEP {
        craft.clock = -1.5;
        craft.direction = -craft.direction;
    }
    game.convoy.patrol = Some(craft);
}

fn hydraulics(game: &mut Game) {
    let floor = game.floor();
    for press in presses(game, floor) {
        let delta = game.player.pos - press.pos;
        if press.phase < DT && delta.z > -2. {
            game.emit(EventKind::Warning, press.pos);
        }
        if (1.0..1.0 + DT).contains(&press.phase) && delta.z > -2. {
            game.emit(EventKind::Crash, press.pos);
        }
        if delta.x.abs() < PRESS_WIDTH * 0.5 + 0.15
            && delta.z.abs() < PRESS_DEPTH * 0.5 + 0.24
            && delta.y + 1.78 - game.player.duck * 0.81 > press.clearance
        {
            if press.phase < 1.13 {
                game.hurt(24, press.pos);
            }
            game.player.pos.z = press.pos.z + delta.z.signum() * (PRESS_DEPTH * 0.5 + 0.26);
            game.player.vel.z = 0.;
        }
    }
}

impl Episode for State {
    fn begin(game: &mut Game) -> bool {
        game.convoy = Self::default();
        game.drones.retain(|node| node.kind < LEAD);
        if game.deck == FINAL {
            return false;
        }
        if game.time == 0. {
            layout(game);
        }
        if game.stage == FLEET {
            sailing(game);
        }
        if !cargo(game.deck) {
            return false;
        }
        game.locked = false;
        match game.deck % SECTION {
            0 | 3 => game.send_courier(),
            4 => game.drop_capsule(),
            _ => {}
        }
        if game.stage == MINE {
            dispatch(game);
        } else if game.deck % SECTION != 1 || game.checkpoint > 0 {
            launch(game);
        }
        if matches!(game.deck % SECTION, 1 | 4 | 6) && game.drones.len() < 4 {
            let flank = side(game.deck);
            game.spawn_drone(Vec3::new(4.3 * flank, 3.1, -12.5), game.deck % 3, 0);
        }
        true
    }

    fn step(game: &mut Game) {
        if game.deck == FINAL {
            return;
        }
        if game.stage == FLEET {
            sailing(game);
        }
        if !cargo(game.deck) {
            return;
        }
        if game.stage == MINE {
            advance(game);
        } else {
            sortie(game);
        }
    }

    fn movement(game: &mut Game, input: Input) -> bool {
        if !cargo(game.deck) {
            return false;
        }
        let current = game.deck;
        game.move_player(input);
        if current != game.deck {
            return true;
        }
        if game.stage == FLEET {
            hydraulics(game);
        } else if game.convoy.shove.length_squared() > 0.01 {
            let floor = game.floor();
            let pos = game.player.pos + game.convoy.shove * DT;
            game.player.pos.x = floor.clamp_x(pos.x, 0.22);
            game.player.pos.z = pos.z.min(floor.center.z + floor.depth * 0.5 - 0.22);
            game.convoy.shove *= 0.89;
        }
        true
    }

    fn direct(game: &mut Game) -> bool {
        cargo(game.deck)
    }

    fn revive(game: &mut Game) {
        if !cargo(game.deck) {
            return;
        }
        game.convoy.shove = Vec3::ZERO;
        let floor = game.floor();
        game.player.pos = floor.center + Vec3::Z * (floor.depth * 0.5 - 3.);
    }

    fn hint(game: &Game) -> Option<(&'static str, &'static str)> {
        if !cargo(game.deck) || game.phase != Phase::Run {
            return None;
        }
        if game.stage == MINE {
            if game
                .convoy
                .ploughs
                .iter()
                .flatten()
                .any(|unit| !unit.passed)
            {
                return Some(("横移或击破雪铲", "DODGE OR BLAST PLOWS"));
            }
        } else {
            if game.convoy.patrol.is_some_and(|craft| craft.locked()) {
                return Some(("横移避开扫射", "DODGE THE SWEEP"));
            }
            if game.convoy.patrol.is_some() && game.encounter < 1.35 {
                return Some(("击落敌机", "FIRE AT THE PATROL"));
            }
            if presses(game, game.floor())
                .any(|press| (0.0..11.).contains(&(game.player.pos.z - press.pos.z)))
            {
                return Some(("绕开冲压臂", "SKIRT THE PRESS"));
            }
            if game.player.pos.z - game.floor().front() < 8. {
                return Some(("顺风跳向圆环", "A  LEAP TO THE RING"));
            }
        }
        None
    }

    fn replace_floor(_game: &Game, index: usize) -> bool {
        cargo(index)
    }

    fn pilot(game: &Game) -> Option<Input> {
        if !cargo(game.deck) || game.phase != Phase::Run {
            return None;
        }
        let mut input = game.pilot_input();
        let pos = game.player.pos;
        let floor = game.floor();
        let edge = pos.z - floor.front();
        if !game.player.grounded || edge < 6. {
            return Some(input);
        }
        let mut lane = None;
        if game.stage == MINE {
            if let Some(unit) = game
                .convoy
                .ploughs
                .iter()
                .flatten()
                .find(|unit| !unit.passed && pos.z - unit.pos.z < 12.)
            {
                lane = Some(-unit.lane.signum() * 3.55);
            }
        } else {
            if let Some(craft) = game.convoy.patrol.filter(|craft| craft.locked()) {
                lane = Some(if craft.target >= 0. { -4.35 } else { 4.35 });
            }
            if let Some(press) =
                presses(game, floor).find(|press| (-2.2..11.).contains(&(pos.z - press.pos.z)))
            {
                lane = Some(-press.side * 3.65);
            }
        }
        if let Some(lane) = lane {
            let across = ((floor.center.x + lane - pos.x) * 0.68).clamp(-1., 1.);
            let stride = if across.abs() > 0.65 { 0.65 } else { 1. };
            let path = Vec3::new(across, 0., -stride).clamp_length_max(1.);
            let (sine, cosine) = game.player.yaw.sin_cos();
            input.forward = (path.x * sine - path.z * cosine).clamp(-1., 1.);
            input.strafe = (path.x * cosine + path.z * sine).clamp(-1., 1.);
        }
        Some(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ploughs_push_once_and_have_two_counters() {
        let mut impact = Game::new(MINE, 0);
        let mut dodge = Game::new(MINE, 0);
        let mut shoot = Game::new(MINE, 0);
        let start = impact.convoy.ploughs[0].unwrap().pos;
        let mut crashes = 0;
        for tick in 0..258 {
            impact.step(Input::default());
            dodge.step(Input {
                strafe: if tick < 32 { -1. } else { 0. },
                ..Input::default()
            });
            shoot.step(Input {
                fire: true,
                ..Input::default()
            });
            crashes += shoot
                .events
                .iter()
                .filter(|event| event.kind == EventKind::Crash)
                .count();
        }
        let lead = impact.convoy.ploughs[0].unwrap();
        assert!(lead.passed && lead.pos.z > start.z + 15.);
        assert_eq!(impact.player.hp, 78);
        assert!(impact.player.pos.x < -1.65);
        assert_eq!(dodge.player.hp, 100);
        assert_eq!(dodge.score, 125);
        assert_eq!(shoot.player.hp, 100);
        assert!(shoot.convoy.ploughs[0].is_none() && crashes > 0);
    }

    #[test]
    fn moving_press_stops_a_sprint_then_releases_it() {
        let mut game = Game::new(FLEET, 0);
        let start = game.floor().center;
        let stride = Input {
            forward: 1.,
            ..Input::default()
        };
        for _ in 0..132 {
            game.step(stride);
        }
        let floor = game.floor();
        let press = presses(&game, floor).next().unwrap();
        assert!(press.clearance < 1.8);
        assert!(game.player.pos.z - press.pos.z > PRESS_DEPTH * 0.5);
        assert!((floor.center.x - start.x).abs() > 1.9);
        assert!((game.player.pos.x - floor.center.x).abs() < 0.05);
        for _ in 0..90 {
            game.step(stride);
        }
        assert!(game.player.pos.z < press.pos.z - PRESS_DEPTH * 0.5);
    }

    #[test]
    fn patrol_commits_to_a_deck_lane_before_firing() {
        let mut stand = Game::new(FLEET, 0);
        let mut dodge = Game::new(FLEET, 0);
        let mut firing = false;
        for _ in 0..208 {
            stand.step(Input::default());
            let move_now = dodge.convoy.patrol.unwrap().locked();
            dodge.step(Input {
                strafe: if move_now { 1. } else { 0. },
                ..Input::default()
            });
            let craft = dodge.convoy.patrol.unwrap();
            if craft.firing() {
                firing = true;
                assert!(craft.target.abs() < 0.05);
            }
        }
        assert!(firing);
        assert_eq!(stand.player.hp, 82);
        assert_eq!(dodge.player.hp, 100);
    }

    #[test]
    fn controller_crosses_both_routes_from_every_checkpoint() {
        for stage in [MINE, FLEET] {
            for checkpoint in 0..CHECKPOINTS {
                let mut game = Game::new(stage, checkpoint);
                let mut crossed = 0;
                for _ in 0..360 * 60 {
                    let input = game.autopilot();
                    assert!([input.forward, input.strafe, input.turn, input.look]
                        .into_iter()
                        .all(|axis| (-1.0..=1.0).contains(&axis)));
                    let previous = game.deck;
                    game.step(input);
                    if game.deck != previous {
                        assert_eq!(game.deck, previous + 1);
                        assert!(game.player.grounded);
                        crossed += 1;
                    }
                    if matches!(game.phase, Phase::Dead | Phase::Clear) {
                        break;
                    }
                }
                assert_eq!(
                    game.phase,
                    Phase::Clear,
                    "stage {stage} checkpoint {checkpoint} deck {}",
                    game.deck
                );
                assert_eq!(crossed, FINAL - checkpoint * SECTION);
                if checkpoint == 0 {
                    assert!((180.0..360.0).contains(&game.time));
                }
            }
        }
    }
}
