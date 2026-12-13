use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Drone(usize),
    Courier,
    Core,
}

#[derive(Clone, Copy)]
struct Aim {
    target: Target,
    pos: Vec3,
    precision: bool,
    error: f32,
}

impl Drone {
    fn radius(&self) -> f32 {
        if self.kind == 4 {
            1.42
        } else {
            DRONE_RADIUS
        }
    }

    fn fly(&mut self, origin: Vec3, stage: usize, player: Vec3) {
        let age = self.age;
        let flank = (self.home.x - origin.x).signum();
        let clock = self.seed + age * [1.28, 1.67, 0.89][self.kind];
        let entry = 1.0 - smooth(age / 1.12);
        let sweep = match self.kind {
            0 => Vec3::new(1.8 * clock.sin(), 0.4 * clock.cos(), 1.1 * clock.cos()),
            1 => Vec3::new(
                2.45 * clock.cos(),
                0.74 * clock.sin(),
                2.6 * (age * 1.4).sin(),
            ),
            _ => Vec3::new(1.3 * clock.sin(), 0.6 * clock.cos(), 0.5 * clock.cos()),
        };
        let delta = self.home.z - origin.z;
        if delta > -8.0 && (stage != 2 || age > 1.85) {
            self.home = self
                .home
                .lerp(origin + Vec3::new(flank * 4.6, 3.2, -13.6), 0.047);
        }
        let approach = if stage == 2 && delta > -8.0 {
            Vec3::X * flank * (1.0 - ((delta - 2.0) * 0.09).abs()).max(0.0) * 6.0
        } else {
            Vec3::ZERO
        };
        self.pos = self.home + sweep + approach + Vec3::new(flank * 4.5, 1.4, -3.0) * entry;
        let forward_push = smooth((origin.z - player.z - 2.0) * 0.38);
        let dive = smooth((age - 2.65 + 1.6 * forward_push) / 1.55);
        let intercept = Vec3::new(
            player.x + 4.35 * (clock + self.seed * 0.4).sin(),
            origin.y + 2.25 + sweep.y * 0.65,
            player.z - 11.6 + sweep.z * 0.68,
        );
        self.pos = self.pos.lerp(intercept, dive);
        self.pos.y = self.pos.y.max(origin.y + 1.55);
    }

    fn run(&mut self, floor: Platform, player: Vec3) {
        let flank = self.home.x;
        let distance = player.z - self.pos.z;
        let passing = distance < 2.1;
        let target = if passing {
            Vec3::new(
                floor.center.x + flank * floor.width * 0.36,
                self.pos.y,
                floor.center.z + floor.depth * 0.5,
            )
        } else {
            let entry = 1.0 - smooth((self.age - 1.9) / 0.75);
            let weave = 1.45 + entry + (1.25 - entry) * (self.age * 2.3 + 1.2).cos();
            Vec3::new(
                floor.clamp_x(player.x + flank * weave, 0.64),
                self.pos.y,
                (player.z - 5.3).max(floor.front() + 0.65),
            )
        };
        let previous = self.pos;
        let speed = if passing { 6.8 } else { 4.3 };
        self.pos += (target - self.pos).clamp_length_max(speed * DT);
        self.pos.x = floor.clamp_x(self.pos.x, 0.64);
        self.pos.y = floor.center.y + 1.18;
        self.pos.z = self.pos.z.clamp(
            floor.front() + 0.65,
            floor.center.z + floor.depth * 0.5 - 0.65,
        );
        let stride = self.pos - previous;
        self.gait += stride.length() * 3.6;
        let facing = if passing {
            target - self.pos
        } else {
            player - self.pos
        };
        self.heading = facing.x.atan2(facing.z);
        if passing && (self.pos.z >= floor.center.z + floor.depth * 0.5 - 0.66 || distance < -5.0) {
            self.hp = 0;
        }
    }
}

impl Game {
    pub(super) fn spawn_barrier(&mut self) {
        let floor = self.floor();
        let pos = Vec3::new(floor.center.x, floor.center.y + 1.9, floor.front() - 3.3);
        self.drones.push(Drone {
            pos,
            home: pos - floor.center,
            kind: 4,
            hp: 36 + self.stage as i32,
            ..Drone::default()
        });
        self.squad += 1;
    }

    pub(super) fn spawn_squad(&mut self) {
        let opening = self.stage == 0 && self.deck == 0;
        let formation = (self.deck * 3 + self.squad + self.stage * 2) % 6;
        let count = if opening {
            2
        } else if (formation == 3 || formation == 5) && self.deck > 0 {
            4
        } else {
            3
        };
        for slot in 0..count {
            let flank = side(slot + self.squad + self.deck);
            let pair = (slot / 2) as f32;
            let angle = if count == 3 && slot == 2 { 0.0 } else { flank };
            let (across, altitude, range) = match formation {
                0 if opening => (angle * 4.6, 4.05 + 0.65 * slot as f32, 14.2),
                0 => (angle * (3.4 + pair), 2.2 + slot as f32 * 0.6, 14.2),
                1 => (angle * (6.3 - pair * 2.0), 3.3 + flank, 16.6 - slot as f32),
                2 => (angle * 3.2, 4.6 - slot as f32 * 1.1, 17.0 - pair * 4.8),
                3 => (
                    angle * (5.3 - pair * 3.2),
                    2.1 + pair * 2.1,
                    13.0 + pair * 4.0,
                ),
                4 => (angle * 5.0, 3.25 + 0.8 * angle, 15.7 - angle * 2.5),
                _ => (
                    angle * (6.0 - pair * 4.0),
                    2.7 + side(slot / 2),
                    16.0 - pair * 2.0,
                ),
            };
            let kind = if opening {
                0
            } else {
                (formation + slot + self.stage) % 3
            };
            let chase = self.stage == 2 && self.squad == 1 && slot == 0;
            let home = Vec3::new(across, altitude, if chase { 12.0 } else { -range });
            self.spawn_drone(home, kind, slot);
        }
        if self.squad == 0 || (self.deck + self.squad + self.stage) % 4 != 3 {
            self.spawn_runner();
        }
        if self.squad == 4 {
            self.spawn_runner();
        }
        self.squad += 1;
        self.next_squad = self.encounter
            + if opening {
                3.65
            } else {
                4.7 + formation as f32 * 0.19
            };
    }

    pub(super) fn spawn_runner(&mut self) {
        let floor = self.floor();
        let front = (floor.front() + 0.65).max(self.player.pos.z - 8.7);
        if self.player.pos.z - front < 4.9 {
            return;
        }
        let mut runners = self.drones.iter().filter(|drone| drone.kind == 3);
        let flank = match runners.next() {
            Some(_) if runners.next().is_some() => return,
            Some(other) => -other.home.x,
            None => -side(self.deck + self.squad),
        };
        let pos = Vec3::new(
            floor.clamp_x(self.player.pos.x + flank * 3.35, 0.64),
            floor.center.y + 1.18,
            front,
        );
        let facing = self.player.pos - pos;
        self.drones.push(Drone {
            pos,
            home: Vec3::X * flank,
            kind: 3,
            hp: 12 + (self.stage / 3) as i32,
            heading: facing.x.atan2(facing.z),
            cooldown: match (self.deck, self.squad) {
                (0, 0) => 2.6,
                (0, 1) => 1.12,
                _ => 1.62,
            },
            ..Drone::default()
        });
    }

    pub(super) fn spawn_escort(&mut self) {
        let flank = side(self.deck);
        self.spawn_drone(Vec3::new(4.2 * flank, 3.0, -14.5), self.stage % 3, 0);
        if self.stage >= 3 {
            self.spawn_drone(Vec3::new(-3.0 * flank, 2.6, -17.0), 0, 1);
        }
    }

    pub(super) fn spawn_drone(&mut self, local: Vec3, kind: usize, slot: usize) {
        let home = self.floor().center + local;
        let seed = (self.deck * 7 + slot * 11 + self.squad * 3) as f32;
        let pos = home + Vec3::new(local.x.signum() * 4.5, 1.4, -3.0);
        self.drones.push(Drone {
            home,
            pos,
            kind,
            seed,
            hp: [12, 15, 19][kind] + (self.stage / 3) as i32,
            cooldown: 2.05 + slot as f32 * 0.72 + if self.deck == 0 { 0.75 } else { 0.0 },
            ..Drone::default()
        });
    }

    pub(super) fn update_drones(&mut self) {
        let floor = self.floor();
        let eye = self.player.eye();
        let forward = self.player.forward();
        for drone in &mut self.drones {
            drone.age += DT;
            if drone.kind >= 5 {
                continue;
            }
            if drone.kind == 4 {
                drone.pos = floor.center + drone.home;
                continue;
            }
            let runner = drone.kind == 3;
            if runner {
                drone.run(floor, self.player.pos);
            } else {
                drone.fly(floor.center, self.stage, self.player.pos);
            }
            let offset = drone.pos - eye;
            let visible = offset.length_squared() > (if runner { 14.0 } else { 25.0 })
                && offset.normalize_or_zero().dot(forward) > 0.86;
            if !visible || self.phase == Phase::Rise {
                drone.cooldown = drone.cooldown.max(0.95);
                drone.charge = 0.0;
                continue;
            }
            drone.cooldown -= DT;
            if drone.cooldown >= 0.38 {
                drone.aim = if runner {
                    self.player.pos.with_y(floor.center.y + 1.62)
                } else {
                    self.player.pos + Vec3::Y * 0.98
                };
            }
            drone.charge = (1.0 - drone.cooldown / 0.9).clamp(0.0, 1.0);
            if drone.cooldown <= 0.0 {
                let speed = 8.8 + 0.62 * self.stage as f32;
                let pos = if runner {
                    drone.pos.with_y(drone.aim.y)
                } else {
                    drone.pos
                };
                self.projectiles.push(Projectile {
                    pos,
                    vel: (drone.aim - pos).normalize_or_zero() * speed,
                    radius: if drone.kind == 2 { 0.28 } else { 0.19 },
                });
                self.events.push(Event {
                    kind: EventKind::EnemyShot,
                    pos,
                });
                drone.cooldown = if runner {
                    2.45
                } else {
                    3.55 + 0.32 * drone.kind as f32
                };
                drone.charge = 0.0;
            }
        }
        self.drones.retain(|drone| drone.hp > 0);
    }

    fn best_aim(&self, direction: Vec3, snap: bool, skip: &[Option<Target>]) -> Option<Aim> {
        let eye = self.player.eye();
        let mut choice: Option<Aim> = None;
        let mut consider = |target, pos: Vec3, radius: f32| {
            if skip.contains(&Some(target)) {
                return;
            }
            let delta = pos - eye;
            let distance = delta.length().max(0.001);
            let ray = delta / distance;
            let along = direction.dot(ray);
            let miss = direction.distance_squared(ray);
            let radius_angle = (radius / distance).min(0.5);
            let allowance = radius_angle + 0.113;
            let vertical = (direction.y - ray.y).powi(2);
            if !snap && (along < 0.0 || miss - vertical * 0.46 > allowance * allowance) {
                return;
            }
            let error = miss + distance * 0.00009;
            if choice.is_none_or(|best| error < best.error) {
                choice = Some(Aim {
                    target,
                    pos,
                    precision: miss <= (radius_angle + 0.024).powi(2),
                    error,
                });
            }
        };
        for (index, drone) in self.drones.iter().enumerate() {
            if snap && drone.kind == 3 && drone.pos.z > eye.z && direction.z < 0.0 {
                continue;
            }
            consider(Target::Drone(index), drone.pos, drone.radius());
        }
        if let Some(courier) = self.courier {
            consider(Target::Courier, courier.pos, 0.98);
        }
        if let Some(boss) = self.boss.filter(|boss| boss.exposed) {
            consider(Target::Core, boss.pos, CORE_RADIUS);
        }
        choice
    }

    pub(super) fn look(&mut self, input: Input) {
        let eye = self.player.eye();
        let forward = self.player.forward();
        if input.snap {
            let destination = self.best_aim(forward, true, &[]).map_or_else(
                || self.boss.map_or(self.goal + Vec3::Y * 1.5, |boss| boss.pos),
                |aim| aim.pos,
            );
            let (yaw, pitch) = aim_angles(destination - eye);
            self.player.yaw = yaw;
            self.player.pitch = pitch.clamp(-0.65, 0.82);
            self.turn_speed = 0.0;
            self.look_speed = 0.0;
            return;
        }
        let focus = if input.fire {
            self.best_aim(forward, false, &[])
                .filter(|aim| (aim.pos - eye).length_squared() > 16.0)
        } else {
            None
        };
        let friction = if focus.is_some() { 0.66 } else { 1.0 };
        let curve = |axis: f32| axis.clamp(-1.0, 1.0) * (0.48 + axis.abs().min(1.0) * 0.52);
        self.turn_speed += (curve(input.turn) * 3.8 * friction - self.turn_speed) * 0.4;
        self.look_speed += (curve(input.look) * 2.15 * friction - self.look_speed) * 0.4;
        let player = &mut self.player;
        if let Some(aim) = focus {
            let (yaw, pitch) = aim_angles(aim.pos - eye);
            let pull = DT * 0.62;
            let turn = (angle_delta(yaw, player.yaw) * 0.08).clamp(-pull, pull);
            player.yaw += turn * (1.0 - input.turn.abs().min(1.0));
            if player.grounded && player.duck < 0.05 {
                player.pitch += ((pitch - player.pitch) * 0.08).clamp(-pull, pull)
                    * (1.0 - input.look.abs().min(1.0));
            }
        }
        player.yaw = angle_delta(player.yaw + self.turn_speed * DT, 0.0);
        player.pitch = (player.pitch + self.look_speed * DT).clamp(-1.22, 1.22);
    }

    pub(super) fn shoot(&mut self, held: bool) {
        self.cooldown = self.cooldown.saturating_sub(1);
        if !held || self.cooldown != 0 {
            return;
        }
        let power = (self.player.spread > 0.0).then_some(self.player.power);
        self.cooldown = match power {
            Some(Power::Rapid) => 3,
            Some(Power::Laser) => 10,
            _ => 7,
        };
        self.player.muzzle = 1.0;
        let eye = self.player.eye();
        let forward = self.player.forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let start = eye + forward * 0.76 + right * 0.22 - Vec3::Y * 0.21;
        self.emit(EventKind::Shot, start);
        if power == Some(Power::Laser) {
            self.beam(start, eye, forward);
        } else {
            let mut struck = [None; 5];
            let rays = if power == Some(Power::Spread) { 5 } else { 1 };
            for (slot, spread) in [0.0, -0.22, 0.22, -0.49, 0.49]
                .into_iter()
                .take(rays)
                .enumerate()
            {
                let direction = (forward + right * spread).normalize();
                let choice = self.best_aim(direction, false, &struck);
                let end = choice.map_or(eye + direction * 44.0, |aim| aim.pos);
                self.tracers.push(Tracer {
                    start,
                    end,
                    life: 0.08,
                });
                let Some(aim) = choice else { continue };
                struck[slot] = Some(aim.target);
                let damage = if power == Some(Power::Rapid) {
                    2
                } else {
                    2 + i32::from(aim.precision)
                        + i32::from(power.is_some() && aim.target == Target::Core)
                };
                self.hit(aim.target, aim.pos, damage);
                if self.phase == Phase::Clear {
                    return;
                }
            }
        }
        self.drones.retain(|drone| drone.hp > 0);
    }

    fn beam(&mut self, start: Vec3, eye: Vec3, forward: Vec3) {
        let direction = self
            .best_aim(forward, false, &[])
            .map_or(forward, |aim| (aim.pos - eye).normalize_or_zero());
        self.tracers.push(Tracer {
            start,
            end: eye + direction * 44.0,
            life: 0.15,
        });
        let intersects = |pos: Vec3, radius: f32| {
            let offset = pos - eye;
            let along = offset.dot(direction).clamp(0.0, 44.0);
            (offset - direction * along).length_squared() <= (radius + 0.24).powi(2)
        };
        if let Some(courier) = self.courier.filter(|unit| intersects(unit.pos, 0.98)) {
            self.hit(Target::Courier, courier.pos, 7);
        }
        for index in 0..self.drones.len() {
            let pos = self.drones[index].pos;
            if intersects(pos, self.drones[index].radius()) {
                self.hit(Target::Drone(index), pos, 7);
            }
        }
        if let Some(boss) = self
            .boss
            .filter(|boss| boss.exposed && intersects(boss.pos, CORE_RADIUS))
        {
            self.hit(Target::Core, boss.pos, 7);
        }
    }

    fn hit(&mut self, target: Target, pos: Vec3, damage: i32) {
        self.player.hit_flash = 1.0;
        match target {
            Target::Courier => self.down_courier(),
            Target::Drone(index) => {
                let drone = &mut self.drones[index];
                drone.hp -= damage;
                drone.flash = 1.0;
                if drone.hp <= 0 {
                    if drone.kind == 4 {
                        self.award(1000);
                        self.emit(EventKind::Breach, pos);
                    }
                    self.kills = self.kills.saturating_add(1);
                    self.combo += 1;
                    self.combo_time = 6.0;
                    self.award(100 * self.combo.min(10));
                    self.emit(EventKind::Kill, pos);
                } else {
                    self.emit(EventKind::Hit, pos);
                }
            }
            Target::Core => {
                let boss = self.boss.as_mut().unwrap();
                boss.hp = (boss.hp - damage).max(0);
                boss.flash = 1.0;
                let clear = boss.hp == 0;
                self.emit(EventKind::BossHit, pos);
                if clear {
                    self.award(5000 + self.player.hp as u32 * 20);
                    self.phase = Phase::Clear;
                    self.phase_time = 0.0;
                    self.drones.clear();
                    self.projectiles.clear();
                    self.waves.clear();
                    self.stripes.clear();
                    self.courier = None;
                    self.pickups.clear();
                    self.bounce = None;
                    self.emit(EventKind::Clear, pos);
                }
            }
        }
    }
}
