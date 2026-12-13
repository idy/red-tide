use super::*;

pub(crate) const WATER: f32 = -1.78;
pub(crate) const LIFT: f32 = -8.6;
pub(crate) const BOOM: f32 = -3.4;
pub(crate) const PANELS: usize = 7;
const SWIM: f32 = WATER - 1.07;
const TIP: f32 = 2.05;
const CUT: f32 = 3.65;
const LANE: f32 = 1.65;
const BOW: f32 = 1.9;
const LIFT_TIME: f32 = 1.85;

#[derive(Debug, Default)]
pub struct State {
    pub elapsed: Option<f32>,
    pub swimming: bool,
    pub lift: Option<f32>,
    boarded: Vec3,
    passed_boom: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Span {
    pub flank: f32,
    bay: f32,
    split: bool,
}

pub(crate) fn span(deck: usize) -> Option<Span> {
    let (flank, bay, split) = match deck {
        1 => (1.0, 5.8, false),
        10 => (-1.0, 6.4, false),
        17 => (1.0, 6.6, true),
        24 => (-1.0, 7.1, true),
        _ => return None,
    };
    Some(Span { flank, bay, split })
}

impl Span {
    pub fn start(self, panel: usize) -> f32 {
        self.bay * panel.min(6) as f32
            - if self.split && panel > 3 {
                self.bay - CUT
            } else {
                0.0
            }
            + if panel == PANELS { TIP } else { 0.0 }
    }

    pub fn breaks(self, panel: usize) -> f32 {
        match panel {
            0 => 0.28,
            3 if self.split => 0.72,
            6 => (self.start(6) - self.bay - 12.0) / SPEED,
            _ => (self.start(panel + 1) - self.bay) / SPEED + 0.51,
        }
    }

    pub fn channel(self, destination: Platform) -> Vec3 {
        destination.center
            + Vec3::new(
                self.flank * (destination.width * 0.5 + LANE),
                WATER,
                destination.depth * 0.5,
            )
    }

    fn distance(self, game: &Game) -> f32 {
        let floor = game.floor();
        floor.center.z + floor.depth * 0.5 - game.player.pos.z
    }

    fn edge(self, game: &Game) -> f32 {
        let distance = self.distance(game);
        if self.split && distance < self.start(4) {
            self.start(3) - distance
        } else {
            self.start(6) - distance
        }
    }

    fn missing(self, game: &Game) -> bool {
        let Some(elapsed) = game.bridge.elapsed else {
            return false;
        };
        let distance = self.distance(game);
        (0..PANELS).any(|panel| {
            elapsed >= self.breaks(panel)
                && distance >= self.start(panel)
                && distance < self.start(panel + 1)
        })
    }

    fn trigger(self, game: &mut Game) {
        game.bridge.elapsed = Some(0.0);
        game.emit(EventKind::Warning, game.player.pos);
        game.spawn_drone(Vec3::new(2.6 * self.flank, 2.6, -12.0), 0, 0);
        if game.deck > 1 {
            game.spawn_drone(Vec3::new(-4.2 * self.flank, 3.6, -15.0), 1, 1);
        }
        if !self.split {
            self.pulse(game);
        }
    }

    fn pulse(self, game: &mut Game) {
        let floor = game.floor();
        let pos = Vec3::new(floor.center.x, 1.46, game.player.pos.z - 19.5);
        game.waves.push(Wave {
            pos,
            width: floor.width + 1.2,
            high: true,
            speed: 10.8,
            eta: 19.5 / 10.8,
            passed: false,
        });
        game.emit(EventKind::Wave, pos);
    }

    fn collapse(self, game: &mut Game) {
        let Some(before) = game.bridge.elapsed else {
            if self.distance(game) > self.bay + 0.45 {
                self.trigger(game);
            }
            return;
        };
        let elapsed = before + DT;
        game.bridge.elapsed = Some(elapsed);
        let floor = game.floor();
        for panel in 0..PANELS {
            let time = self.breaks(panel);
            if before < time && elapsed >= time {
                let center = (self.start(panel) + self.start(panel + 1)) * 0.5;
                let pos = floor.center
                    + Vec3::new(
                        side(panel) * self.flank * 1.75,
                        0.32,
                        floor.depth * 0.5 - center,
                    );
                game.emit(EventKind::Crash, pos);
            }
        }
        if self.split && before < 1.62 && elapsed >= 1.62 && !game.bridge.swimming {
            self.pulse(game);
        }
    }

    fn river_goal(self, game: &Game) -> Vec3 {
        let channel = self.channel(game.destination());
        let offset = game.player.pos - channel;
        let aligned = offset.x * self.flank > -1.05;
        let along = if aligned { LIFT } else { BOW + 0.2 };
        channel + Vec3::new(0.0, -1.1, along)
    }

    fn splash(self, game: &mut Game) {
        game.bridge.swimming = true;
        game.bridge.elapsed.get_or_insert(0.0);
        game.drones.clear();
        game.waves.clear();
        game.projectiles.clear();
        game.pickups.clear();
        game.player.vel *= 0.55;
        game.player.vel.y = 0.0;
        game.missed = false;
        game.jump_buffer = 0.0;
        game.coyote = 0.0;
        game.goal = self.river_goal(game);
        game.emit(EventKind::Splash, game.player.pos.with_y(WATER));
    }

    fn swim(self, game: &mut Game, input: Input) {
        let channel = self.channel(game.destination());
        let back = game.floor().center.z + game.floor().depth * 0.5;
        let player = &mut game.player;
        let (sine, cosine) = player.yaw.sin_cos();
        let movement = Vec3::new(
            input.strafe * cosine + input.forward * sine,
            0.0,
            input.strafe * sine - input.forward * cosine,
        )
        .clamp_length_max(1.0);
        let diving = if input.duck { 1.0 } else { 0.0 };
        player.duck += (diving - player.duck).clamp(-0.085, 0.085);
        player.vel +=
            (movement * (5.45 - player.duck * 0.8) - player.vel).clamp_length_max(24.0 * DT);
        let before = player.pos - channel;
        player.pos += player.vel * DT;
        let bob = 0.055 * (game.time * 5.2).sin();
        player.pos.y = SWIM + bob - player.duck * 1.08;

        let mut offset = player.pos - channel;
        if offset.z < 5.0 {
            let current = smooth((5.0 - offset.z) / 3.0) * (-movement.z).max(0.0);
            offset.x -= offset.x.clamp(-1.0, 1.0) * current * 4.2 * DT;
        }
        if offset.z < BOW && offset.x * self.flank < -LANE + 0.32 {
            if before.z < BOW - 0.001 && before.x * self.flank > -LANE + 0.26 {
                offset.x = (-LANE + 0.32) * self.flank;
            } else {
                offset.z = BOW.min(before.z + 2.0 * DT);
            }
        }
        player.pos.x = (channel.x + offset.x).clamp(-5.8, 5.8);
        player.pos.z = (channel.z + offset.z).clamp(channel.z + LIFT - 0.9, back - 0.2);
        if !game.bridge.passed_boom && offset.z <= BOOM + 0.35 {
            game.bridge.passed_boom = true;
            if player.duck < 0.63 {
                game.hurt(8, channel + Vec3::Z * BOOM);
            } else {
                game.award(150);
            }
        }
        if offset.z <= LIFT + 1.18 && offset.x.abs() < 1.48 {
            game.bridge.lift = Some(0.0);
            game.bridge.swimming = false;
            game.bridge.boarded = game.player.pos - channel;
            game.player.vel = Vec3::ZERO;
            game.emit(EventKind::Splash, game.player.pos.with_y(WATER));
        }
    }

    fn ride(self, game: &mut Game, progress: f32) {
        let progress = (progress + DT / LIFT_TIME).min(1.0);
        game.bridge.lift = Some(progress);
        let channel = self.channel(game.destination());
        let platform = Vec3::new(0.0, game.bridge.lift_height() - WATER, LIFT);
        let step = smooth((progress - 0.67) / 0.33);
        game.player.pos = channel + game.bridge.boarded.lerp(platform, smooth(progress / 0.24))
            - Vec3::X * self.flank * step * (LANE + 0.86);
        game.player.duck = (game.player.duck - 0.1).max(0.0);
        if progress >= 1.0 {
            game.player.grounded = true;
            game.deck += 1;
            game.emit(EventKind::Land, game.player.pos);
            game.arrive();
        }
    }
}

impl State {
    pub(crate) fn lift_height(&self) -> f32 {
        (WATER + 0.07) * (1.0 - smooth((self.lift.unwrap_or(0.0) - 0.22) / 0.45))
    }

    fn layout(game: &mut Game) {
        let mut shift = 0.0;
        for surface in game.route.iter_mut().skip(1) {
            if let Some(bridge) = span(surface.index) {
                let depth = bridge.start(PANELS);
                let extra = depth - surface.depth;
                surface.width = 7.6;
                surface.depth = depth;
                surface.center.z += extra * 0.5;
                shift += extra;
            } else if let Some(bridge) = span(surface.index - 1) {
                surface.width = 6.4;
                surface.center.x = -bridge.flank * 1.65;
            }
            surface.center.z -= shift;
        }
        game.rebuild();
    }
}

impl Episode for State {
    fn begin(game: &mut Game) -> bool {
        game.bridge = Self::default();
        if game.time == 0.0 {
            Self::layout(game);
        }
        let Some(bridge) = span(game.deck) else {
            return false;
        };
        game.locked = false;
        game.drones.clear();
        game.projectiles.clear();
        game.drop_capsule();
        game.pickups[0] = game.floor().center
            + Vec3::new(-bridge.flank * 0.86, 1.0, game.floor().depth * 0.5 - 8.5);
        true
    }

    fn step(game: &mut Game) {
        let Some(bridge) = span(game.deck) else {
            return;
        };
        bridge.collapse(game);
        if game.bridge.swimming || game.bridge.lift.is_some() {
            game.goal = bridge.river_goal(game);
            game.platforms[2].mark = None;
        }
    }

    fn movement(game: &mut Game, input: Input) -> bool {
        let Some(bridge) = span(game.deck) else {
            return false;
        };
        if let Some(progress) = game.bridge.lift {
            bridge.ride(game, progress);
        } else if game.bridge.swimming {
            bridge.swim(game, input);
        } else {
            let deck = game.deck;
            if bridge.missing(game) {
                game.player.grounded = false;
                game.missed = true;
            } else if game.player.pos.y >= -0.54 {
                game.missed = false;
            }
            game.move_player(input);
            if game.deck != deck {
                game.award(350);
            } else if game.player.pos.y < -0.54 {
                let destination = game.destination();
                game.player.vel.z = game.player.vel.z.max(-2.2);
                game.player.pos.z = game
                    .player
                    .pos
                    .z
                    .max(destination.center.z + destination.depth * 0.5 + 0.85);
                if game.player.pos.y < -2.42 {
                    bridge.splash(game);
                }
            }
        }
        true
    }

    fn direct(game: &mut Game) -> bool {
        span(game.deck).is_some()
    }

    fn pilot(game: &Game) -> Option<Input> {
        let bridge = span(game.deck)?;
        if game.bridge.lift.is_some() {
            return Some(Input::default());
        }
        let mut input = game.pilot_input();
        let pos = game.player.pos;
        let mut travel = game.destination().center;
        if game.bridge.swimming {
            let offset = pos.z - bridge.channel(game.destination()).z;
            input.duck = (BOOM - 1.1..-0.7).contains(&offset);
            input.look = ((-0.09 - game.player.pitch) * 6.0).clamp(-1.0, 1.0);
            let exit = bridge.channel(game.destination()) - Vec3::Z * 3.0;
            let (heading, _) = aim_angles(exit - pos);
            let yaw = if offset > 0.0 { heading } else { 0.0 };
            input.turn = (angle_delta(yaw, game.player.yaw) * 3.0).clamp(-1.0, 1.0);
            travel = bridge.river_goal(game);
        } else {
            input.duck = game
                .waves
                .iter()
                .any(|wave| !wave.passed && wave.eta < 0.56);
            input.jump = game.player.grounded && bridge.edge(game) < 0.98;
            if !input.fire {
                let pitch = if bridge.edge(game) < 8.0 {
                    -0.22
                } else {
                    -0.07
                };
                input.look = ((pitch - game.player.pitch) * 5.0).clamp(-1.0, 1.0);
            }
            travel.z = pos.z - 4.0;
        }
        let delta = (travel - pos).with_y(0.0).clamp_length_max(1.0);
        let (sine, cosine) = game.player.yaw.sin_cos();
        input.forward = (delta.x * sine - delta.z * cosine).clamp(-1.0, 1.0);
        input.strafe = (delta.x * cosine + delta.z * sine).clamp(-1.0, 1.0);
        Some(input)
    }

    fn revive(game: &mut Game) {
        if span(game.deck).is_some() {
            game.player.pos = game.floor().center + Vec3::Z * (game.floor().depth * 0.5 - 2.55);
            game.bridge = Self::default();
            game.drones.clear();
        }
    }

    fn hint(game: &Game) -> Option<(&'static str, &'static str)> {
        let bridge = span(game.deck)?;
        Some(if game.bridge.lift.is_some() {
            ("升降台上升", "LIFT RISING")
        } else if game.bridge.swimming {
            if game.bridge.passed_boom {
                ("游向升降台", "SWIM TO THE LIFT")
            } else {
                ("按住 B 潜过红线", "HOLD B TO DIVE")
            }
        } else if game.bridge.elapsed.is_none() {
            ("前方断桥，冲刺", "BRIDGE OUT  /  RUN")
        } else if bridge.edge(game) < 3.5 && game.player.grounded {
            ("桥边按 A 跳跃", "A  JUMP AT THE EDGE")
        } else {
            ("桥在坍塌，快跑", "BRIDGE FALLING  /  RUN")
        })
    }

    fn replace_floor(_game: &Game, index: usize) -> bool {
        span(index).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approach(checkpoint: usize) -> Game {
        let mut game = Game::new(0, checkpoint);
        for _ in 0..60 * 90 {
            game.step(game.autopilot());
            if span(game.deck).is_some() {
                return game;
            }
        }
        panic!("No viaduct reached from checkpoint {checkpoint}");
    }

    #[test]
    fn pilot_outruns_the_chain_and_jumps_each_breach() {
        for checkpoint in 0..CHECKPOINTS - 1 {
            let mut game = approach(checkpoint);
            let deck = game.deck;
            let mut jumps = 0;
            let mut crashes = 0;
            let mut ahead = false;
            let mut ducked = false;
            let mut fired = false;
            for _ in 0..600 {
                let input = game.autopilot();
                game.step(input);
                ducked |= game.player.duck > 0.6;
                fired |= input.fire;
                assert!(
                    !game.bridge.swimming && game.bridge.lift.is_none(),
                    "deck {deck}"
                );
                for event in &game.events {
                    match event.kind {
                        EventKind::Crash => {
                            if crashes == 0 {
                                assert!(event.pos.z > game.player.pos.z);
                            }
                            ahead |= event.pos.z < game.player.pos.z;
                            crashes += 1;
                        }
                        EventKind::Jump => jumps += 1,
                        _ => {}
                    }
                }
                if game.deck != deck {
                    break;
                }
            }
            assert_eq!(game.deck, deck + 1);
            assert_eq!(crashes, PANELS);
            assert!(ahead && ducked && fired);
            assert_eq!(jumps, if checkpoint < 2 { 1 } else { 2 });
        }
    }

    #[test]
    fn safe_approach_then_stall_drops_into_navigable_water() {
        let mut game = approach(0);
        let health = game.player.hp;
        for _ in 0..600 {
            game.step(Input::default());
        }
        assert_eq!(game.player.hp, health);
        assert!(game.bridge.elapsed.is_none() && game.player.grounded);
        for _ in 0..360 {
            let mut input = game.autopilot();
            if game.bridge.elapsed.is_some_and(|elapsed| elapsed > 1.05) {
                input.forward = 0.0;
                input.strafe = 0.0;
            }
            game.step(input);
            if game.bridge.swimming {
                break;
            }
        }
        assert!(game.bridge.swimming);
        let start = game.player.pos;
        for _ in 0..240 {
            game.step(Input::default());
        }
        assert_eq!(game.deck, 1);
        assert!(game.player.pos.distance(start) < 1.0);
        for _ in 0..45 {
            game.step(Input {
                strafe: 1.0,
                duck: true,
                ..Input::default()
            });
        }
        assert!(game.player.eye().y < WATER && game.player.pos.x > start.x + 1.0);
        for _ in 0..720 {
            game.step(game.autopilot());
            if game.deck == 2 {
                break;
            }
        }
        assert_eq!(game.deck, 2);
        assert!(start.z - game.player.pos.z > 20.0);
    }

    #[test]
    fn missing_a_jump_requires_swimming_and_riding_the_lift() {
        for dive in [true, false] {
            let mut game = approach(0);
            for _ in 0..600 {
                let mut input = game.autopilot();
                input.jump = false;
                game.step(input);
                if game.bridge.swimming {
                    break;
                }
            }
            assert!(
                game.bridge.swimming
                    && game
                        .events
                        .iter()
                        .any(|event| event.kind == EventKind::Splash)
            );
            let entry = game.player.pos;
            let health = game.player.hp;
            let mut submerged = false;
            let mut ride = 0;
            for _ in 0..600 {
                let mut input = game.autopilot();
                input.duck &= dive;
                let before = game.player.pos;
                game.step(input);
                assert!(before.distance(game.player.pos) < 0.5);
                submerged |= game.player.eye().y < WATER;
                ride += usize::from(game.bridge.lift.is_some());
                if game.deck == 2 {
                    break;
                }
            }
            assert_eq!(game.deck, 2);
            assert_eq!(submerged, dive);
            assert_eq!(health - game.player.hp, if dive { 0 } else { 8 });
            assert!(ride > 90 && entry.z - game.player.pos.z > 8.0);
            assert!(game.player.grounded && game.player.pos.y == game.floor().center.y);
            assert!(!game.bridge.swimming && game.bridge.lift.is_none());
        }
    }
}
