use super::*;

const ORBIT: usize = 2;
const ASCENTS: [f32; SECTION] = [34., 16., 0., 39., 0., 0., 24.];
const SALVOS: [usize; SECTION] = [3, 2, 0, 4, 0, 0, 3];
const BURNERS: [usize; SECTION] = [3, 2, 0, 3, 1, 0, 2];
const ROW_SPACING: f32 = 10.5;
const PREHEAT: f32 = 0.82;
const EXTEND: f32 = 0.34;
const RETRACT: f32 = 2.71;
const COOL: f32 = 3.05;
const PERIOD: f32 = 4.75;
const TRIGGER: f32 = 10.85;
const CONTACT: f32 = 0.58;

#[derive(Debug, Default)]
pub struct State {
    initialized: bool,
    base: f32,
    previous_height: f32,
    next_drop: f32,
    salvos: usize,
    pub safe: i32,
    pub fall: Option<f32>,
    pub jets: Vec<Jet>,
}

#[derive(Debug, Clone, Copy)]
pub struct Jet {
    pub pos: Vec3,
    pub high: bool,
    pub direction: f32,
    pub span: f32,
    trigger: f32,
    age: Option<f32>,
    burned: bool,
    crossed: bool,
}

pub fn elevator(index: usize) -> bool {
    index < FINAL && ASCENTS[index % SECTION] > 0.
}

pub fn shaft_top(game: &Game, index: usize) -> Vec3 {
    let origin = game.route[index].center;
    origin.with_y(game.route[index + 1].center.y - 0.68)
}

fn layout(game: &mut Game) {
    let orbit = game.stage == ORBIT;
    let mut altitude = 0.;
    let mut edge = 0.;
    for floor in &mut game.route {
        let index = floor.index;
        let slot = index % SECTION;
        let section = index / SECTION;
        let mirror = side(section);
        let gap = if orbit {
            [2.6, 2.2, 2.7, 2.3, 2.45, 2.65, 2.3][slot]
        } else {
            [2.6, 2.9, 2.3, 2.85, 2.55, 2.8, 2.4][slot]
        };
        if index != FINAL {
            if orbit {
                floor.width = [10.2, 8.4, 5.9, 10.2, 6.4, 10., 9.][slot];
                floor.depth = [11., 9., 7.4, 11., 7.8, 12., 10.][slot];
                floor.center.x = [0., -3.3, 1.65, 2.7, -2.7, -1., 2.8][slot] * mirror;
            } else {
                floor.width = [8., 6.8, 5.8, 7.6, 6.5, 10., 7.2][slot];
                floor.depth = [39., 28., 9., 39., 18., 12., 28.][slot];
                floor.center.x = [0., 3.6, -1.2, -3.4, 2.1, 1., -2.7][slot] * mirror;
            }
        }
        if index > 0 {
            floor.center.z = edge - gap - floor.depth * 0.5;
        }
        edge = floor.front();
        if orbit {
            floor.center.y += altitude;
            altitude += ASCENTS[slot] + 0.68;
        }
    }
    game.platforms.clear();
    game.rebuild();
    let floor = game.floor();
    game.player.pos = floor.center
        + Vec3::Z
            * if game.deck == FINAL {
                3.
            } else {
                floor.depth * 0.5 - 2.5
            };
    if game.deck == FINAL {
        game.update_boss();
    }
    game.climb.initialized = true;
}

pub fn burners(floor: Platform) -> impl Iterator<Item = Jet> {
    let count = if floor.index == FINAL {
        0
    } else {
        BURNERS[floor.index % SECTION]
    };
    (0..count).map(move |row| Jet::new(floor, row))
}

pub fn flame_height(high: bool) -> f32 {
    if high {
        1.57
    } else {
        0.45
    }
}

impl Jet {
    fn new(floor: Platform, row: usize) -> Self {
        let count = BURNERS[floor.index % SECTION];
        let section = floor.index / SECTION;
        let order = floor.index + row;
        let high = order % 2 == 1;
        let proximity = (row + section + usize::from(count == 1)) % 2 == 1;
        let direction = side(order + floor.index / 3);
        let stagger = [0., 1.25, -1.1, 1.65][section];
        let offset = ROW_SPACING * (row + 1) as f32 + if row == 1 { stagger } else { 0. };
        let span = floor.width + 0.42;
        let pos = floor.center
            + Vec3::new(
                -direction * span * 0.5,
                flame_height(high),
                floor.depth * 0.5 - offset,
            );
        Self {
            pos,
            direction,
            span,
            high,
            trigger: if row == 0 { 7.8 } else { TRIGGER },
            age: (!proximity)
                .then_some((1.08 + 0.76 * row as f32 + section as f32 * 0.49) % PERIOD),
            burned: false,
            crossed: false,
        }
    }

    pub fn heat(&self) -> f32 {
        self.age.map_or(0., |age| {
            (age / PREHEAT).min(1.) * (1. - smooth((age - RETRACT) / (COOL - RETRACT)))
        })
    }

    pub fn reach(&self) -> f32 {
        self.age.map_or(0., |age| {
            self.span
                * smooth((age - PREHEAT) / EXTEND)
                * (1. - smooth((age - RETRACT) / (COOL - RETRACT)))
        })
    }

    fn advance(&mut self, floor: Platform, player: Vec3) -> bool {
        self.pos.y = floor.center.y + flame_height(self.high);
        if self.age.is_none() && player.z - self.pos.z < self.trigger {
            self.age = Some(if self.trigger < TRIGGER { 0.72 } else { 0.56 });
            return true;
        }
        if let Some(age) = &mut self.age {
            *age += DT;
            if *age >= PERIOD {
                *age -= PERIOD;
                return true;
            }
        }
        false
    }

    fn touches(&self, player: Player) -> bool {
        let offset = player.pos - self.pos;
        let distance = offset.x * self.direction;
        let top = 1.81 - player.duck * 0.8;
        offset.z.abs() < CONTACT
            && distance > 0.
            && distance < self.reach() + 0.2
            && offset.y < 0.27
            && offset.y + top > -0.27
    }

    fn requires_dodge(&self, distance: f32) -> bool {
        self.age.is_none_or(|age| {
            let arrival = age + (distance / SPEED).max(0.);
            arrival < COOL || arrival > PERIOD + PREHEAT - 0.24
        })
    }
}

fn run_furnace(game: &mut Game) {
    let floor = game.floor();
    let player = game.player.pos;
    for index in 0..game.climb.jets.len() {
        let jet = &mut game.climb.jets[index];
        if jet.advance(floor, player) && (player.z - jet.pos.z).abs() < 13. {
            let pos = jet.pos;
            game.emit(EventKind::Warning, pos);
        }
    }
    if let Some(last) = game.climb.jets.last() {
        if player.z > last.pos.z - CONTACT {
            game.locked = true;
            game.open_time = 0.;
        } else {
            game.locked = false;
        }
    }
}

fn fire_contact(game: &mut Game) {
    for index in 0..game.climb.jets.len() {
        let jet = &mut game.climb.jets[index];
        if jet.touches(game.player) {
            jet.burned = true;
            let pos = game.player.pos.with_y(jet.pos.y);
            game.hurt(20, pos);
        } else if !jet.crossed && game.player.pos.z < jet.pos.z - CONTACT {
            jet.crossed = true;
            let points = if jet.burned {
                0
            } else if jet.reach() > 0. {
                180
            } else {
                80
            };
            game.award(points);
        }
    }
}

fn lift_duration(game: &Game) -> f32 {
    0.65 + SALVOS[game.deck % SECTION] as f32 * interval(game)
}

fn interval(game: &Game) -> f32 {
    2.22 - game.checkpoint as f32 * 0.13
}

fn run_lift(game: &mut Game) {
    let slot = game.deck % SECTION;
    let duration = lift_duration(game);
    if game.encounter > duration + DT {
        return;
    }
    let phase = (game.encounter / duration).min(1.);
    let ramp = 0.1;
    let nearest_end = phase.min(1. - phase);
    let travel = (nearest_end + (ramp - nearest_end).max(0.).powi(2) / (2. * ramp) - ramp * 0.5)
        / (1. - ramp);
    let fraction = if phase < 0.5 { travel } else { 1. - travel };
    game.route[game.deck].center.y = game.climb.base + ASCENTS[slot] * fraction;
    game.locked = phase < 1.;
    game.open_time = 0.;
    game.rebuild();
    let floor = game.floor();
    if !game.player.grounded && game.guarded_jump {
        game.player.pos.y += floor.center.y - game.climb.previous_height;
    }
    game.climb.previous_height = floor.center.y;
    let period = interval(game);
    let state = &mut game.climb;
    if state.salvos < SALVOS[slot] && game.encounter >= state.next_drop {
        let sequence = [1, -1, 0, 1, 0, -1, 1, 0, -1];
        state.safe = sequence[(slot + state.salvos + game.checkpoint * 3) % sequence.len()]
            * side(game.deck) as i32;
        state.salvos += 1;
        state.next_drop += period;
        game.emit(EventKind::Warning, floor.center);
    }
    let state = &mut game.climb;
    let safe = floor.center.x + state.safe as f32 * floor.width / 3.;
    if state.salvos > 0 && game.encounter < state.next_drop {
        let progress = (game.encounter - state.next_drop + period) / (period - 0.42);
        if progress < 1. {
            state.fall = Some(progress.clamp(0., 1.));
        } else if state.fall.take().is_some() {
            let player = game.player.pos;
            let pos = Vec3::new(player.x, floor.center.y, player.z);
            if (player.x - safe).abs() > floor.width / 6. {
                game.hurt(18, pos);
            } else {
                game.award(150);
            }
            let impact = floor.center.x
                + if game.climb.safe < 0 {
                    floor.width / 3.
                } else {
                    -floor.width / 3.
                };
            game.emit(
                EventKind::Crash,
                Vec3::new(impact, floor.center.y, floor.center.z - 2.),
            );
        }
    }
    if game.locked {
        game.goal = Vec3::new(safe, floor.center.y, floor.front() - 2.5);
    }
}

fn steer(game: &Game, target: Vec3, pitch: f32) -> Input {
    let player = game.player;
    let delta = target - player.pos;
    let direction = (delta.with_y(0.) * 1.12).clamp_length_max(1.);
    let (sine, cosine) = player.yaw.sin_cos();
    Input {
        strafe: (direction.x * cosine + direction.z * sine).clamp(-1., 1.),
        forward: (direction.x * sine - direction.z * cosine).clamp(-1., 1.),
        turn: (-player.yaw * 2.2).clamp(-0.72, 0.72),
        look: ((pitch - player.pitch) * 3.1).clamp(-0.62, 0.62),
        ..Input::default()
    }
}

fn upcoming(game: &Game) -> Option<(Jet, f32)> {
    game.climb.jets.iter().copied().find_map(|jet| {
        let distance = game.player.pos.z - jet.pos.z;
        (distance > -0.9).then_some((jet, distance))
    })
}

impl Episode for State {
    fn begin(game: &mut Game) -> bool {
        if !game.climb.initialized {
            layout(game);
        }
        game.climb.jets.clear();
        game.climb.fall = None;
        if game.deck == FINAL {
            return false;
        }
        let slot = game.deck % SECTION;
        game.drones.clear();
        game.projectiles.clear();
        if slot == 5 {
            return false;
        }
        let floor = game.floor();
        if game.stage == ORBIT {
            if elevator(game.deck) {
                game.locked = true;
                game.climb.base = floor.center.y;
                game.climb.previous_height = floor.center.y;
                game.climb.next_drop = 0.18;
                game.climb.salvos = 0;
                game.climb.safe = 0;
                if slot == 3 {
                    game.send_courier();
                }
            } else {
                game.passage_attack();
                game.spawn_escort();
            }
        } else if BURNERS[slot] > 0 {
            game.locked = true;
            game.climb.jets.extend(burners(floor));
            if slot == 3 {
                game.spawn_escort();
            }
        } else {
            game.passage_attack();
        }
        if slot == 2 || slot == 4 {
            game.drop_capsule();
        }
        true
    }

    fn step(game: &mut Game) {
        if game.phase != Phase::Run {
            return;
        }
        if game.stage == ORBIT {
            if elevator(game.deck) {
                run_lift(game);
            }
        } else {
            run_furnace(game);
        }
    }

    fn movement(game: &mut Game, input: Input) -> bool {
        if game.climb.jets.is_empty() {
            return false;
        }
        let deck = game.deck;
        game.move_player(input);
        if deck == game.deck && game.phase == Phase::Run {
            fire_contact(game);
        }
        true
    }

    fn direct(game: &mut Game) -> bool {
        game.phase == Phase::Run && game.deck % SECTION != 5
    }

    fn replace_floor(game: &Game, index: usize) -> bool {
        game.stage == ORBIT && elevator(index)
    }

    fn revive(game: &mut Game) {
        let floor = game.floor();
        if let Some(jet) = game.climb.jets.iter().find(|jet| !jet.crossed) {
            game.player.pos.z = jet.pos.z + 5.8;
        } else if !game.climb.jets.is_empty() {
            game.player.pos.z = floor.front() + 4.;
        } else if game.stage == ORBIT && elevator(game.deck) {
            game.player.pos.z = floor.center.z + floor.depth * 0.5 - 2.5;
        }
    }

    fn pilot(game: &Game) -> Option<Input> {
        if game.phase != Phase::Run {
            return None;
        }
        let floor = game.floor();
        if game.stage == ORBIT && elevator(game.deck) && game.locked {
            let mut target = floor.center + Vec3::Z * (floor.depth * 0.5 - 1.35);
            target.x += game.climb.safe as f32 * floor.width * 0.269;
            let mut input = steer(game, target, -0.035);
            input.fire = game.courier.is_some();
            return Some(input);
        }
        if let Some((jet, distance)) = upcoming(game) {
            let target = floor.center - Vec3::Z * floor.depth * 0.5;
            let mut input = steer(game, target, -0.17);
            if jet.requires_dodge(distance) || game.player.duck > 0.1 {
                input.jump = !jet.high && distance < 2.85 && distance > 1. && game.player.grounded;
                input.duck = jet.high && distance < 2.1;
            }
            input.fire = !game.drones.is_empty();
            return Some(input);
        }
        None
    }

    fn hint(game: &Game) -> Option<(&'static str, &'static str)> {
        if game.phase != Phase::Run {
            return None;
        }
        if game.climb.fall.is_some() {
            return Some(match game.climb.safe {
                -1 => ("左侧安全", "DODGE LEFT"),
                1 => ("右侧安全", "DODGE RIGHT"),
                _ => ("中间安全", "TAKE CENTER"),
            });
        }
        if let Some((jet, distance)) = upcoming(game) {
            if !jet.requires_dodge(distance) && distance > 0. {
                return Some(("向前冲过", "RUN THROUGH"));
            }
            if distance > 5.3 {
                return Some(if jet.high {
                    ("前方高火", "HIGH JET AHEAD")
                } else {
                    ("前方低火", "LOW JET AHEAD")
                });
            }
            return Some(if jet.high {
                ("高火  B 蹲下", "HIGH JET   B DUCK")
            } else {
                ("低火  A 跳过", "LOW JET   A JUMP")
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascent_rewards_the_marked_lane_and_releases_at_the_ledge() {
        let mut idle = Game::new(ORBIT, 0);
        let mut dodging = Game::new(ORBIT, 0);
        let start = dodging.player.pos;
        let mut warnings = 0;
        let mut crashes = 0;
        for _ in 0..480 {
            let before = dodging.player.pos.y;
            idle.step(Input::default());
            dodging.step(dodging.autopilot());
            assert!((0.0..0.1).contains(&(dodging.player.pos.y - before)));
            if dodging
                .events
                .iter()
                .any(|event| event.kind == EventKind::Warning)
            {
                warnings += 1;
                assert!(dodging.climb.fall.is_some());
            }
            if dodging
                .events
                .iter()
                .any(|event| event.kind == EventKind::Crash)
            {
                crashes += 1;
                assert_eq!(dodging.score, 150 * crashes);
                assert_eq!(dodging.player.hp, 100);
            }
            if !dodging.locked {
                break;
            }
        }
        assert_eq!((warnings, crashes), (3, 3));
        assert!(idle.player.hp < 100);
        assert!(!dodging.locked);
        assert!(dodging.player.pos.y - start.y >= 33.99);
        assert!((dodging.player.pos.z - start.z).abs() < 2.);
        assert!((dodging.goal.y - dodging.player.pos.y - 0.68).abs() < 0.001);
    }

    fn sprint(jump: usize, duck: usize, ticks: usize) -> Game {
        let mut game = Game::new(5, 0);
        for tick in 1..=ticks {
            game.step(Input {
                forward: 1.,
                jump: tick == jump,
                duck: tick >= duck,
                ..Input::default()
            });
        }
        game
    }

    #[test]
    fn opening_requires_a_running_jump_then_a_duck() {
        for takeoff in [27, 45, 58] {
            let game = sprint(takeoff, 134, 180);
            assert_eq!(game.player.hp, 100);
            assert!(game.climb.jets[1].crossed);
            assert_eq!(game.score, 360);
        }
        assert_eq!(sprint(0, 134, 180).player.hp, 80);
        assert_eq!(sprint(45, 999, 180).player.hp, 80);
        assert_eq!(sprint(0, 999, 180).player.hp, 60);
    }

    #[test]
    fn timed_jet_retracts_and_proximity_jet_waits_for_approach() {
        let mut game = Game::new(5, 0);
        let mut ticks_off = 0;
        for _ in 0..285 {
            game.step(Input::default());
            assert!(game.climb.jets[1].age.is_none());
            if game.climb.jets[0].reach() == 0. {
                ticks_off += 1;
            }
        }
        assert!((149..=153).contains(&ticks_off));
        let mut approach = Game::new(5, 0);
        let mut visible = [0; 2];
        let mut partial = false;
        for tick in 1..=170 {
            approach.step(approach.autopilot());
            for (row, jet) in approach.climb.jets.iter().take(2).enumerate() {
                let distance = approach.player.pos.z - jet.pos.z;
                if jet.reach() >= jet.span * 0.99 && distance > 2.5 {
                    visible[row] += 1;
                }
                if row == 1 && jet.reach() > 0. && jet.reach() < jet.span {
                    partial = true;
                    assert!(tick > 60 && distance > 5.);
                }
            }
        }
        assert!(
            partial && visible.iter().all(|ticks| *ticks >= 30),
            "{visible:?}"
        );
        assert_eq!(approach.player.hp, 100);
    }

    #[test]
    fn both_climbs_reach_the_summit_from_each_checkpoint() {
        for stage in [ORBIT, 5] {
            for start in 0..CHECKPOINTS {
                let mut game = Game::new(stage, start);
                let mut landings = 0;
                for _ in 0..60 * 360 {
                    let deck = game.deck;
                    game.step(game.autopilot());
                    if game.deck != deck {
                        assert!(game.player.grounded && game.deck == deck + 1);
                        landings += 1;
                    }
                    if matches!(game.phase, Phase::Clear | Phase::Dead) {
                        break;
                    }
                }
                assert_eq!(game.phase, Phase::Clear, "stage {stage} checkpoint {start}");
                assert_eq!(landings, FINAL - start * SECTION);
                if start == 0 {
                    assert!((180.0..360.0).contains(&game.time));
                }
            }
        }
    }
}
