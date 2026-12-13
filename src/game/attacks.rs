use super::*;

#[derive(Clone, Copy)]
enum Attack {
    Low,
    High,
    Lane,
    Ring,
    Press,
    Volley,
    TwinVolley,
    Swarm,
    Breach,
}

use Attack::*;

const SURGES: [[Attack; 2]; 8] = [
    [High, Low],
    [Low, Ring],
    [Ring, Ring],
    [Press, Lane],
    [Volley, TwinVolley],
    [Press, Press],
    [Swarm, Low],
    [High, Ring],
];

const PATTERNS: [[Attack; 10]; 8] = [
    [Low, High, Lane, Low, Lane, High, Low, Low, High, Lane],
    [Low, Lane, High, Low, Volley, Low, High, Lane, Low, Ring],
    [Ring, High, Ring, Low, Lane, Ring, Ring, Volley, High, Low],
    [Lane, Press, Lane, Low, Lane, Ring, Press, High, Lane, Low],
    [Volley, High, Ring, Low, Lane, High, Volley, Low, Ring, High],
    [Press, Low, Ring, High, Press, Lane, Low, Low, Press, High],
    [
        Swarm, High, Volley, Lane, Low, Ring, Swarm, Low, High, Volley,
    ],
    [Ring, Low, High, Lane, Volley, Ring, High, Low, Swarm, Lane],
];

impl Game {
    pub(super) fn gap_center(&self) -> f32 {
        let left = self.stripes[0];
        let right = self.stripes[1];
        (left.center.x + right.center.x + (left.width - right.width) * 0.5) * 0.5
    }

    pub(super) fn passage_attack(&mut self) {
        self.launch(if self.stage == 2 { Ring } else { Press });
    }

    pub(super) fn direct(&mut self) {
        match self.phase {
            Phase::Run => {
                if !self.locked || !route::arena(self.deck) {
                    return;
                }
                let squads = if self.deck == 0 {
                    3
                } else if self.deck % SECTION == 3 {
                    4
                } else {
                    5
                };
                if self.squad == squads && self.drones.is_empty() {
                    self.locked = false;
                    self.courier = None;
                    self.player.hp = (self.player.hp + 12).min(100);
                    self.stripes.clear();
                    self.waves.clear();
                    self.projectiles.clear();
                    return;
                }
                if self.squad < squads && self.encounter >= self.next_squad && self.drones.len() < 5
                {
                    if self.deck % SECTION == 5 && self.squad + 1 == squads {
                        if self.drones.is_empty() {
                            self.spawn_barrier();
                        }
                    } else {
                        self.spawn_squad();
                    }
                }
                if self.encounter >= self.next_attack {
                    let attack = if self.stage == 0 && self.deck < SECTION
                        || self.deck == 0 && self.pattern == 0
                    {
                        Lane
                    } else {
                        PATTERNS[self.stage][(self.pattern + self.deck * 3) % 10]
                    };
                    self.launch(if matches!(attack, Swarm) {
                        Lane
                    } else {
                        attack
                    });
                    self.next_attack = self.encounter + 4.55
                        - 0.19 * self.stage as f32
                        - 0.19 * self.checkpoint as f32;
                }
            }
            Phase::Rise => {
                if self.phase_time >= RISE_TIME {
                    self.phase = Phase::Boss;
                    self.phase_time = 0.0;
                    self.next_attack = 0.65;
                    self.next_pickup = 1.0;
                }
                self.update_boss();
            }
            Phase::Boss => {
                self.update_boss();
                if self.phase_time >= self.next_attack {
                    let boss = self.boss.unwrap();
                    let pressure = 1.0 - boss.hp as f32 / boss.max_hp as f32;
                    let pair = SURGES[self.stage];
                    let can_start = self.stage != 3 || self.pattern.is_multiple_of(3);
                    let attack = if pressure >= 0.5 && self.surge == 0 && can_start {
                        self.surge = 1;
                        pair[0]
                    } else if self.surge == 1 {
                        self.surge = 2;
                        pair[1]
                    } else if self.stage == 3 && self.pattern % 3 == 2 {
                        Breach
                    } else {
                        PATTERNS[self.stage][self.pattern % 10]
                    };
                    self.launch(attack);
                    self.next_attack = if self.surge == 1 {
                        self.phase_time + 1.94 - self.stage as f32 * 0.05
                    } else if self.stage == 3 {
                        0.65 + self.pattern as f32 * 2.3
                    } else {
                        self.phase_time + 2.87 - 0.075 * self.stage as f32 - 0.52 * pressure
                    };
                }
                if self.phase_time >= self.next_pickup {
                    self.send_courier();
                    self.next_pickup = self.phase_time + 10.2;
                }
            }
            Phase::Dead | Phase::Clear => {}
        }
    }

    pub(super) fn update_boss(&mut self) {
        let floor = self.route[FINAL].center;
        let time = if self.phase == Phase::Rise {
            0.0
        } else {
            self.phase_time
        };
        let cycle = |length: f32| time % length;
        let intro = if self.phase == Phase::Rise {
            smooth(self.phase_time / RISE_TIME)
        } else {
            1.0
        };
        let mut rise = intro;
        let mut twin = None;
        let offset = match self.stage {
            0 => Vec3::new(
                3.25 * (time * 0.78).sin(),
                3.35 + (time * 1.8).sin(),
                -18.5 + (time * 1.4).sin() * 1.4,
            ),
            1 => {
                let tide = cycle(8.5);
                rise *= 1.0 - smooth((tide - 6.2) / 0.85) + smooth((tide - 7.6) / 0.9);
                Vec3::new(4.45 * (time * 0.52).sin(), 3.3 + (time * 1.2).sin(), -17.5)
            }
            2 => Vec3::new(
                4.7 * (time * 0.83).cos(),
                4.5 + 1.75 * (time * 0.83).sin(),
                -19.0,
            ),
            3 => {
                let dig = cycle(6.9);
                rise *= 1.0 - smooth((dig - 5.0) / 0.65) + smooth((dig - 6.12) / 0.78);
                let flank = side((time / 6.9) as usize);
                Vec3::new(
                    flank * (3.2 + 1.85 * (time * 1.35).sin()),
                    2.8 + (time * 2.0).sin() * 0.45,
                    -16.0,
                )
            }
            4 => {
                let flank = side((time / 4.8) as usize);
                let height = 1.12 * (time * 1.55).sin() * flank;
                twin = Some(
                    floor + Vec3::new(-6.45 * flank, 4.3 - height - (1.0 - intro) * 8.0, -18.0),
                );
                Vec3::new(6.45 * flank, 4.3 + height, -18.0)
            }
            5 => Vec3::new(
                2.65 * (time * 0.85).sin(),
                4.5 - 2.1 * (time * 1.4).sin().max(0.0).powi(4),
                -17.0,
            ),
            6 => Vec3::new(
                6.3 * (time * 0.59).sin(),
                5.4 + 1.48 * (time * 1.5).cos(),
                -21.0,
            ),
            _ => Vec3::new(
                5.45 * (time * 1.04).sin(),
                3.75 + 1.42 * (time * 2.08).sin(),
                -17.0 - 3.1 * (time * 0.72).cos(),
            ),
        };
        let pos = floor + offset - Vec3::Y * (1.0 - rise) * 8.5;
        let max_hp = [1160, 1050, 1270, 1060, 1180, 1300, 1250, 1400][self.stage];
        let previous = self.boss;
        self.boss = Some(Boss {
            pos,
            max_hp,
            hp: previous.map_or(max_hp, |boss| boss.hp),
            flash: previous.map_or(0.0, |boss| boss.flash),
            rise,
            twin,
            exposed: self.phase == Phase::Boss && rise >= 0.7 && !self.shielded(),
        });
    }

    fn launch(&mut self, attack: Attack) {
        let floor = self.floor();
        let center = floor.center;
        let player = self.player.pos;
        let delay = 1.66 - self.stage as f32 * 0.056;
        let mut stripe = |lateral, distance, width, depth| {
            self.stripes.push(Stripe {
                center: Vec3::new(lateral, center.y, distance),
                width,
                depth,
                eta: delay,
                duration: delay,
            });
        };
        match attack {
            Low | High => {
                let high = matches!(attack, High);
                let speed = 10.8 + self.stage as f32 * 0.38;
                let pos = Vec3::new(
                    center.x,
                    center.y + if high { 1.46 } else { 0.42 },
                    player.z - delay * speed,
                );
                self.waves.push(Wave {
                    pos,
                    width: floor.width + 3.0,
                    high,
                    speed,
                    eta: delay,
                    passed: false,
                });
                self.emit(EventKind::Wave, pos);
            }
            Ring => {
                let gap_center = center.x + side(self.pattern + self.deck) * (floor.width * 0.22);
                let left = center.x - floor.width * 0.5;
                let right = center.x + floor.width * 0.5;
                let gap = if floor.width < 7.0 { 1.05 } else { 1.65 };
                let left_width = gap_center - gap - left;
                let right_width = right - gap_center - gap;
                stripe(left + left_width * 0.5, center.z, left_width, floor.depth);
                stripe(
                    right - right_width * 0.5,
                    center.z,
                    right_width,
                    floor.depth,
                );
                self.emit(
                    EventKind::Warning,
                    Vec3::new(gap_center, center.y, center.z),
                );
            }
            Lane => {
                stripe(
                    player.x,
                    center.z,
                    3.0 + self.stage as f32 * 0.17,
                    floor.depth,
                );
                self.emit(EventKind::Warning, player);
            }
            Breach => {
                let cycle = (self.phase_time / 6.9) as usize + 1;
                let lateral =
                    center.x + side(cycle) * (3.2 + 1.85 * (cycle as f32 * 6.9 * 1.35).sin());
                stripe(lateral, center.z, 5.5, floor.depth);
                self.emit(EventKind::Warning, Vec3::new(lateral, center.y, center.z));
            }
            Press => {
                stripe(center.x, player.z, floor.width, 4.15);
                self.emit(EventKind::Warning, player);
            }
            Volley | TwinVolley => {
                let pos = self.boss.filter(|boss| boss.exposed).map_or(
                    center - Vec3::Z * 18.0 + Vec3::Y * 3.5,
                    |boss| {
                        if matches!(attack, TwinVolley) {
                            boss.twin.unwrap_or(boss.pos)
                        } else {
                            boss.pos
                        }
                    },
                );
                for offset in [-3.2, 0.0, 3.2] {
                    let target = player + Vec3::new(offset, 0.95, 0.0);
                    self.projectiles.push(Projectile {
                        pos,
                        vel: (target - pos) / delay,
                        radius: 0.3,
                    });
                }
                self.emit(EventKind::EnemyShot, pos);
            }
            Swarm => {
                if self.drones.len() < 3 {
                    self.spawn_escort();
                }
            }
        }
        self.pattern += 1;
    }

    pub(super) fn hazards(&mut self) {
        let player = self.player.pos;
        let mut danger = None;
        let mut dodged = false;
        let floor = self.floor();
        self.stripes.retain_mut(|stripe| {
            let before = stripe.eta;
            stripe.eta -= DT;
            if before > 0.0 && stripe.eta <= 0.0 {
                let delta = player - stripe.center;
                if delta.x.abs() < stripe.width * 0.5 && delta.z.abs() < stripe.depth * 0.5 {
                    danger = Some(stripe.center);
                } else {
                    dodged = true;
                }
            }
            stripe.eta > -0.22
        });
        let crouched = self.player.duck >= 0.58;
        self.waves.retain_mut(|wave| {
            wave.pos.z += wave.speed * DT;
            wave.eta = (player.z - wave.pos.z) / wave.speed;
            if !wave.passed && wave.eta <= 0.0 {
                wave.passed = true;
                let avoided = if wave.high {
                    crouched
                } else {
                    player.y > floor.center.y + 0.49
                };
                if !avoided && (wave.pos.x - player.x).abs() < wave.width * 0.5 {
                    danger = Some(wave.pos);
                } else {
                    dodged = true;
                }
            }
            wave.pos.z < floor.center.z + floor.depth * 0.5 + 1.0
        });
        let height = 1.53 - self.player.duck * 0.77;
        let forward = self.player.forward();
        self.projectiles.retain_mut(|shot| {
            shot.pos += shot.vel * DT;
            let closest = player + Vec3::Y * (shot.pos.y - player.y).clamp(0.35, height);
            if shot.pos.distance_squared(closest) <= (0.35 + shot.radius).powi(2) {
                if shot.vel.normalize_or_zero().dot(forward) < -0.82 {
                    danger = Some(shot.pos);
                }
                return false;
            }
            shot.pos.distance_squared(player) < 42.0 * 42.0 && shot.pos.y > floor.center.y - 2.0
        });
        if let Some(pos) = danger {
            self.hurt(if self.stage < 4 { 16 } else { 20 }, pos);
        } else if dodged {
            self.award(50);
        }
    }
}
