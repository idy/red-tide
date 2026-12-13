use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Drone(usize),
    Core,
}

#[derive(Clone, Copy)]
struct Aim {
    target: Target,
    pos: Vec3,
    precision: bool,
    error: f32,
}

impl Game {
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
        self.squad += 1;
        self.next_squad = self.encounter
            + if opening {
                3.65
            } else {
                4.7 + formation as f32 * 0.19
            };
    }

    pub(super) fn spawn_escort(&mut self) {
        let flank = side(self.deck);
        self.spawn_drone(Vec3::new(4.2 * flank, 3.0, -14.5), self.stage % 3, 0);
        if self.stage >= 3 {
            self.spawn_drone(Vec3::new(-3.0 * flank, 2.6, -17.0), 0, 1);
        }
    }

    fn spawn_drone(&mut self, local: Vec3, kind: usize, slot: usize) {
        let home = self.floor().center + local;
        let seed = (self.deck * 7 + slot * 11 + self.squad * 3) as f32;
        let pos = home + Vec3::new(local.x.signum() * 4.5, 1.4, -3.0);
        self.drones.push(Drone {
            home,
            pos,
            kind,
            seed,
            hp: [12, 15, 19][kind] + (self.stage / 3) as i32,
            flash: 0.0,
            charge: 0.0,
            age: 0.0,
            aim: Vec3::ZERO,
            cooldown: 2.05 + slot as f32 * 0.72 + if self.deck == 0 { 0.75 } else { 0.0 },
        });
    }

    pub(super) fn update_drones(&mut self) {
        let origin = self.floor().center;
        let eye = self.player.eye();
        let forward = self.player.forward();
        for drone in &mut self.drones {
            drone.age += DT;
            let age = drone.age;
            let flank = (drone.home.x - origin.x).signum();
            let clock = drone.seed + age * [1.28, 1.67, 0.89][drone.kind];
            let entry = 1.0 - smooth(age / 1.12);
            let sweep = match drone.kind {
                0 => Vec3::new(1.8 * clock.sin(), 0.4 * clock.cos(), 1.1 * clock.cos()),
                1 => Vec3::new(
                    2.45 * clock.cos(),
                    0.74 * clock.sin(),
                    2.6 * (age * 1.4).sin(),
                ),
                _ => Vec3::new(1.3 * clock.sin(), 0.6 * clock.cos(), 0.5 * clock.cos()),
            };
            let delta = drone.home.z - origin.z;
            if delta > -8.0 && (self.stage != 2 || age > 3.5) {
                drone.home = drone
                    .home
                    .lerp(origin + Vec3::new(flank * 4.6, 3.2, -13.6), 0.047);
            }
            let approach = if self.stage == 2 && delta > -8.0 {
                Vec3::X * flank * (1.0 - ((delta - 2.0) * 0.09).abs()).max(0.0) * 6.0
            } else {
                Vec3::ZERO
            };
            drone.pos = drone.home + sweep + approach + Vec3::new(flank * 4.5, 1.4, -3.0) * entry;
            drone.pos.y = drone.pos.y.max(origin.y + 1.55);
            let offset = drone.pos - eye;
            let visible =
                offset.length_squared() > 25.0 && offset.normalize_or_zero().dot(forward) > 0.86;
            if !visible || self.phase == Phase::Rise {
                drone.cooldown = drone.cooldown.max(0.95);
                drone.charge = 0.0;
                continue;
            }
            drone.cooldown -= DT;
            if drone.cooldown >= 0.38 {
                drone.aim = self.player.pos + Vec3::Y * 0.98;
            }
            drone.charge = (1.0 - drone.cooldown / 0.9).clamp(0.0, 1.0);
            if drone.cooldown <= 0.0 {
                let speed = 8.8 + 0.62 * self.stage as f32;
                self.projectiles.push(Projectile {
                    pos: drone.pos,
                    vel: (drone.aim - drone.pos).normalize_or_zero() * speed,
                    radius: if drone.kind == 2 { 0.28 } else { 0.19 },
                });
                self.events.push(Event {
                    kind: EventKind::EnemyShot,
                    pos: drone.pos,
                });
                drone.cooldown = 3.55 + 0.32 * drone.kind as f32;
                drone.charge = 0.0;
            }
        }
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
            consider(Target::Drone(index), drone.pos, DRONE_RADIUS);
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
        self.cooldown = 7;
        self.player.muzzle = 1.0;
        let eye = self.player.eye();
        let forward = self.player.forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let start = eye + forward * 0.76 + right * 0.22 - Vec3::Y * 0.21;
        self.emit(EventKind::Shot, start);
        let powered = self.player.spread > 0.0;
        let mut struck = [None; 3];
        for (slot, spread) in [0.0, -0.215, 0.215].into_iter().enumerate() {
            if !powered && slot > 0 {
                break;
            }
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
            self.player.hit_flash = 1.0;
            let damage = if aim.precision { 3 } else { 2 };
            match aim.target {
                Target::Drone(index) => {
                    let drone = &mut self.drones[index];
                    drone.hp -= damage;
                    drone.flash = 1.0;
                    if drone.hp <= 0 {
                        self.kills = self.kills.saturating_add(1);
                        self.combo += 1;
                        self.combo_time = 6.0;
                        self.award(100 * self.combo.min(10));
                        self.emit(EventKind::Kill, end);
                    } else {
                        self.emit(EventKind::Hit, end);
                    }
                }
                Target::Core => {
                    let boss = self.boss.as_mut().unwrap();
                    boss.hp = (boss.hp - damage - i32::from(powered)).max(0);
                    boss.flash = 1.0;
                    let clear = boss.hp == 0;
                    self.emit(EventKind::BossHit, end);
                    if clear {
                        self.award(5000 + self.player.hp as u32 * 20);
                        self.phase = Phase::Clear;
                        self.phase_time = 0.0;
                        self.drones.clear();
                        self.projectiles.clear();
                        self.waves.clear();
                        self.stripes.clear();
                        self.emit(EventKind::Clear, end);
                        return;
                    }
                }
            }
        }
        self.drones.retain(|drone| drone.hp > 0);
    }
}
