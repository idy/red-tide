use episodes::episode;
pub use episodes::Episode;
use glam::Vec3;
#[path = "game/bloom.rs"]
pub mod bloom;
#[path = "game/bridge.rs"]
pub mod bridge;
#[path = "game/climb.rs"]
pub mod climb;
#[path = "game/convoy.rs"]
pub mod convoy;
#[path = "game/episodes.rs"]
mod episodes;
#[path = "game/locks.rs"]
pub mod locks;

#[path = "game/attacks.rs"]
mod attacks;
#[path = "game/combat.rs"]
mod combat;
#[path = "game/pilot.rs"]
mod pilot;
#[path = "game/route.rs"]
mod route;
#[path = "game/supply.rs"]
mod supply;
#[cfg(test)]
#[path = "game/tests.rs"]
mod tests;

pub const DT: f32 = 1.0 / 60.0;
pub const EXTRACTION: f32 = 6.8;
pub const CHECKPOINTS: usize = 5;
pub const DRONE_RADIUS: f32 = 0.68;
pub const CORE_RADIUS: f32 = 2.5;
pub const PICKUP_RADIUS: f32 = 0.55;
const SECTION: usize = 7;
const FINAL: usize = SECTION * (CHECKPOINTS - 1);
const SPEED: f32 = 7.6;
const RISE_TIME: f32 = 2.25;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub forward: f32,
    pub strafe: f32,
    pub turn: f32,
    pub look: f32,
    pub jump: bool,
    pub duck: bool,
    pub fire: bool,
    pub snap: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Run,
    Rise,
    Boss,
    Dead,
    Clear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Crash,
    Splash,
    Pulse,
    Shot,
    Hit,
    Kill,
    Breach,
    Hurt,
    Jump,
    Land,
    Drop,
    Pickup,
    Checkpoint,
    Warning,
    Wave,
    EnemyShot,
    Rise,
    BossHit,
    Death,
    Clear,
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub kind: EventKind,
    pub pos: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Spread,
    Rapid,
    Laser,
}

#[derive(Clone, Copy, Debug)]
pub struct Courier {
    pub pos: Vec3,
    pub power: Power,
    age: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub grounded: bool,
    pub duck: f32,
    pub hp: i32,
    pub invulnerable: f32,
    pub power: Power,
    pub spread: f32,
    pub muzzle: f32,
    pub hit_flash: f32,
    pub hurt_flash: f32,
}

impl Player {
    fn new(pos: Vec3) -> Self {
        Self {
            pos,
            vel: Vec3::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            grounded: true,
            duck: 0.0,
            hp: 100,
            invulnerable: 0.0,
            power: Power::Spread,
            spread: 0.0,
            muzzle: 0.0,
            hit_flash: 0.0,
            hurt_flash: 0.0,
        }
    }

    pub fn eye(&self) -> Vec3 {
        self.pos + Vec3::Y * (1.65 - 0.83 * self.duck)
    }

    pub fn forward(&self) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();
        Vec3::new(sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Platform {
    pub index: usize,
    pub center: Vec3,
    pub width: f32,
    pub depth: f32,
    pub checkpoint: bool,
    pub active: bool,
    pub mark: Option<Vec3>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Drone {
    pub pos: Vec3,
    pub kind: usize,
    pub hp: i32,
    pub flash: f32,
    pub charge: f32,
    pub gait: f32,
    pub heading: f32,
    pub age: f32,
    home: Vec3,
    seed: f32,
    cooldown: f32,
    aim: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Boss {
    pub pos: Vec3,
    pub hp: i32,
    pub max_hp: i32,
    pub flash: f32,
    pub rise: f32,
    pub exposed: bool,
    pub twin: Option<Vec3>,
}

#[derive(Clone, Copy, Debug)]
pub struct Projectile {
    pub pos: Vec3,
    pub vel: Vec3,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub pos: Vec3,
    pub width: f32,
    pub high: bool,
    pub speed: f32,
    pub eta: f32,
    passed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Stripe {
    pub center: Vec3,
    pub width: f32,
    pub depth: f32,
    pub eta: f32,
    pub duration: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Tracer {
    pub start: Vec3,
    pub end: Vec3,
    pub life: f32,
}

#[derive(Debug)]
pub struct Game {
    pub bridge: bridge::State,
    pub locks: locks::State,
    pub climb: climb::State,
    pub convoy: convoy::State,
    pub bloom: bloom::State,
    pub stage: usize,
    pub checkpoint: usize,
    pub phase: Phase,
    pub time: f32,
    pub phase_time: f32,
    pub progress: f32,
    pub score: u32,
    pub combo: u32,
    pub kills: u32,
    pub player: Player,
    pub platforms: Vec<Platform>,
    pub drones: Vec<Drone>,
    pub boss: Option<Boss>,
    pub projectiles: Vec<Projectile>,
    pub waves: Vec<Wave>,
    pub stripes: Vec<Stripe>,
    pub courier: Option<Courier>,
    pub pickup_power: Power,
    pub pickups: Vec<Vec3>,
    pub tracers: Vec<Tracer>,
    pub events: Vec<Event>,
    pub goal: Vec3,
    pub locked: bool,
    pub water: Option<f32>,
    pub wind: Vec3,
    pub plate: bool,
    pub deck: usize,
    route: Vec<Platform>,
    saved_score: u32,
    saved_kills: u32,
    before_death: Option<(Phase, f32)>,
    encounter: f32,
    open_time: f32,
    squad: usize,
    next_squad: f32,
    pattern: usize,
    surge: usize,
    next_attack: f32,
    next_pickup: f32,
    bounce: Option<supply::Bounce>,
    cooldown: u32,
    combo_time: f32,
    turn_speed: f32,
    look_speed: f32,
    jump_buffer: f32,
    coyote: f32,
    hold_edge: bool,
    guarded_jump: bool,
    missed: bool,
}

impl Game {
    pub fn leaving(&self) -> bool {
        self.stage == 7 && self.phase == Phase::Clear && self.phase_time > 0.68
    }

    pub fn result_ready(&self) -> bool {
        let duration = if self.stage == 7 && self.phase == Phase::Clear {
            EXTRACTION
        } else {
            0.68
        };
        matches!(self.phase, Phase::Dead | Phase::Clear) && self.phase_time > duration
    }

    pub fn new(stage: usize, checkpoint: usize) -> Self {
        let stage = stage.min(7);
        let checkpoint = checkpoint.min(CHECKPOINTS - 1);
        let deck = checkpoint * SECTION;
        let route = route::build(stage);
        let pos = route[deck].center + Vec3::Z * 3.0;
        let mut game = Self {
            bridge: Default::default(),
            locks: Default::default(),
            climb: Default::default(),
            convoy: Default::default(),
            bloom: Default::default(),
            stage,
            checkpoint,
            phase: Phase::Run,
            time: 0.0,
            phase_time: 0.0,
            progress: deck as f32 / FINAL as f32,
            score: 0,
            combo: 0,
            kills: 0,
            player: Player::new(pos),
            platforms: Vec::with_capacity(6),
            drones: Vec::with_capacity(12),
            boss: None,
            projectiles: Vec::with_capacity(24),
            waves: Vec::with_capacity(4),
            stripes: Vec::with_capacity(6),
            courier: None,
            pickup_power: Power::Spread,
            pickups: Vec::with_capacity(3),
            tracers: Vec::with_capacity(6),
            events: Vec::with_capacity(16),
            goal: pos,
            locked: false,
            water: None,
            wind: Vec3::ZERO,
            plate: false,
            deck,
            route,
            saved_score: 0,
            saved_kills: 0,
            before_death: None,
            encounter: 0.0,
            open_time: 0.0,
            squad: 0,
            next_squad: 0.0,
            pattern: 0,
            surge: 0,
            next_attack: 0.0,
            next_pickup: 0.0,
            bounce: None,
            cooldown: 0,
            combo_time: 0.0,
            turn_speed: 0.0,
            look_speed: 0.0,
            jump_buffer: 0.0,
            coyote: 0.0,
            hold_edge: true,
            guarded_jump: false,
            missed: false,
        };
        game.arrive();
        game.events.clear();
        game
    }

    pub fn preview(stage: usize, boss: bool) -> Self {
        let mut game = Self::new(stage, if boss { CHECKPOINTS - 1 } else { 0 });
        if boss {
            game.phase = Phase::Boss;
            game.update_boss();
            game.next_attack = 0.3;
            for _ in 0..85 {
                game.step(Input::default());
            }
        } else {
            let moment = [580, 22, 94, 24, 148, 57, 52, 40][game.stage];
            for _ in 0..moment {
                game.step(game.autopilot());
            }
        }
        game.events.clear();
        game
    }

    pub fn step(&mut self, input: Input) {
        self.events.clear();
        self.phase_time += DT;
        self.tracers.retain_mut(|tracer| {
            tracer.life -= DT;
            tracer.life > 0.0
        });
        let player = &mut self.player;
        for drone in &mut self.drones {
            drone.flash = fade_hit(drone.flash);
        }
        if let Some(boss) = self.boss.as_mut() {
            boss.flash = fade_hit(boss.flash);
        }
        player.muzzle = (player.muzzle - DT * 12.0).max(0.0);
        player.hit_flash = (player.hit_flash - DT * 6.0).max(0.0);
        player.hurt_flash = (player.hurt_flash - DT * 2.5).max(0.0);
        if matches!(self.phase, Phase::Dead | Phase::Clear) {
            return;
        }
        self.time += DT;
        player.invulnerable = (player.invulnerable - DT).max(0.0);
        player.spread = (player.spread - DT).max(0.0);
        self.combo_time -= DT;
        if self.combo_time <= 0.0 {
            self.combo = 0;
        }
        let was_locked = self.locked;
        let starting_deck = self.deck;
        self.encounter += DT;
        self.update_decks();
        if self.phase != Phase::Dead {
            episode!(self, step);
        }
        if self.phase == Phase::Dead {
            return;
        }
        self.update_supply();
        self.look(input);
        if !episode!(self, movement, input) {
            self.move_player(input);
        }
        if self.phase == Phase::Dead {
            return;
        }
        self.collect();
        if !episode!(self, direct) {
            self.direct();
        }
        if was_locked && !self.locked && self.deck == starting_deck && self.phase == Phase::Run {
            self.emit(EventKind::Pulse, self.goal);
        }
        self.update_drones();
        self.shoot(input.fire);
        if self.phase == Phase::Run && self.drones.is_empty() {
            self.next_squad = self.next_squad.min(self.encounter + 0.6);
        }
        if self.phase != Phase::Clear {
            self.hazards();
        }
    }

    pub fn retry(&mut self) {
        let mut replay = Self::new(self.stage, self.checkpoint);
        replay.restore_score(self.saved_score, self.saved_kills);
        *self = replay;
    }

    pub fn revive(&mut self) {
        if self.phase != Phase::Dead {
            return;
        }
        let Some((phase, time)) = self.before_death.take() else {
            return;
        };
        self.phase = phase;
        self.phase_time = time;
        self.projectiles.clear();
        self.waves.clear();
        self.stripes.clear();
        self.tracers.clear();
        self.events.clear();
        self.open_time = 0.0;
        self.cooldown = 0;
        self.turn_speed = 0.0;
        self.look_speed = 0.0;
        self.jump_buffer = 0.0;
        self.coyote = 0.0;
        self.hold_edge = true;
        self.guarded_jump = false;
        self.missed = false;
        self.rebuild();
        self.player = Player {
            invulnerable: 2.0,
            ..Player::new(self.floor().center)
        };
        episode!(self, revive);
    }

    pub fn restore_score(&mut self, score: u32, kills: u32) {
        self.score = score;
        self.saved_score = score;
        self.kills = kills;
        self.saved_kills = kills;
    }

    pub fn autopilot(&self) -> Input {
        if matches!(self.phase, Phase::Dead | Phase::Clear) {
            return Input::default();
        }
        episode!(self, pilot).unwrap_or_else(|| self.pilot_input())
    }

    fn emit(&mut self, kind: EventKind, pos: Vec3) {
        self.events.push(Event { kind, pos });
    }

    fn hurt(&mut self, damage: i32, pos: Vec3) {
        if self.player.invulnerable > 0.0 || self.phase == Phase::Dead {
            return;
        }
        self.player.hp = (self.player.hp - damage).max(0);
        self.player.invulnerable = 1.32;
        self.player.hurt_flash = 1.0;
        self.combo = 0;
        self.emit(EventKind::Hurt, pos);
        if self.player.hp == 0 {
            self.before_death = Some((self.phase, self.phase_time));
            self.phase = Phase::Dead;
            self.phase_time = 0.0;
            self.emit(EventKind::Death, self.player.pos);
        }
    }

    fn award(&mut self, points: u32) {
        self.score = self.score.saturating_add(points);
    }
}

fn side(index: usize) -> f32 {
    if index & 1 == 0 {
        1.0
    } else {
        -1.0
    }
}

fn fade_hit(intensity: f32) -> f32 {
    if intensity < 0.0005 {
        0.0
    } else {
        intensity * 0.32
    }
}

fn smooth(fraction: f32) -> f32 {
    let amount = fraction.clamp(0.0, 1.0);
    amount * amount * (3.0 - 2.0 * amount)
}

fn aim_angles(offset: Vec3) -> (f32, f32) {
    (
        offset.x.atan2(-offset.z),
        offset.y.atan2(offset.x.hypot(offset.z)),
    )
}

fn angle_delta(target: f32, current: f32) -> f32 {
    let angle = target - current;
    angle.sin().atan2(angle.cos())
}
