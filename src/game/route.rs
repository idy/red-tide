use super::*;

pub(super) fn arena(index: usize) -> bool {
    matches!(index % SECTION, 0 | 3 | 5)
}

fn lift(stage: usize, index: usize) -> f32 {
    if arena(index) {
        return 0.0;
    }
    match stage {
        2 => 2.6,
        5 if matches!(index % SECTION, 2 | 4 | 6) => 3.3,
        _ => 0.0,
    }
}

pub(super) fn build(stage: usize) -> Vec<Platform> {
    let mut decks = Vec::with_capacity(FINAL + 1);
    let mut center = Vec3::ZERO;
    let mut previous_depth = 12.0;
    for index in 0..=FINAL {
        let section = index / SECTION;
        let step = index % SECTION;
        let sign = side(section);
        let offset = |shape: [f32; SECTION]| shape[step] * sign;
        let (lateral, rise, gap, narrow) = match stage {
            0 => (
                offset([0.0, 0.0, 0.0, 0.3, 1.4, 0.0, -0.8]),
                0.0,
                1.75 + 0.31 * section as f32,
                8.8,
            ),
            1 => (
                offset([0.0, 2.8, -0.8, -2.5, 1.4, 2.2, -1.6]),
                1.05,
                1.85,
                4.8,
            ),
            2 => (
                offset([0.0, -2.0, 1.0, 2.2, -2.3, -1.3, 2.0]),
                0.0,
                2.35,
                6.0,
            ),
            3 => (
                offset([0.0, 6.9, -0.2, -7.1, 0.1, 7.1, 0.0]),
                0.0,
                1.25,
                6.0,
            ),
            4 => (
                offset([0.0, -3.0, 3.0, 6.0, 0.0, -5.5, -2.0]),
                0.3,
                3.7,
                6.0,
            ),
            5 => (
                offset([0.0, -1.8, 1.6, 1.6, -2.8, -0.6, 2.4]),
                0.45,
                2.4,
                5.7,
            ),
            6 => (
                offset([0.0, 4.6, -1.3, -5.0, 1.0, 4.0, -1.4]),
                0.0,
                4.5 + section as f32 * 0.28,
                6.5,
            ),
            _ => (
                offset([0.0, -3.1, 1.7, 3.8, -1.2, -4.4, 0.8]),
                0.3 * side(index),
                3.05,
                6.4,
            ),
        };
        let (width, depth) = if index == FINAL {
            (15.0, 16.0)
        } else if arena(index) {
            (if stage == 3 { 8.6 } else { 10.0 }, 12.0)
        } else {
            (
                narrow,
                if stage == 0 {
                    11.5
                } else {
                    7.6 + (index % 3) as f32
                },
            )
        };
        if index > 0 {
            center = Vec3::new(
                lateral,
                center.y + lift(stage, index - 1) + rise,
                center.z - gap - (depth + previous_depth) * 0.5,
            );
        }
        previous_depth = depth;
        decks.push(Platform {
            index,
            center,
            width,
            depth,
            checkpoint: step == 0,
            active: false,
            mark: None,
        });
    }
    decks
}

impl Platform {
    pub fn front(&self) -> f32 {
        self.center.z - self.depth * 0.5
    }

    fn contains(&self, pos: Vec3, margin: f32) -> bool {
        (pos.x - self.center.x).abs() <= self.width * 0.5 + margin
            && (pos.z - self.center.z).abs() <= self.depth * 0.5 + margin
    }

    pub(super) fn clamp_x(&self, lateral: f32, margin: f32) -> f32 {
        let reach = self.width * 0.5 - margin;
        lateral.clamp(self.center.x - reach, self.center.x + reach)
    }
}

impl Game {
    pub(super) fn floor(&self) -> Platform {
        self.platforms[usize::from(self.deck > 0)]
    }

    pub(super) fn destination(&self) -> Platform {
        self.platforms[usize::from(self.deck > 0) + 1]
    }

    pub(super) fn arrive(&mut self) {
        self.encounter = 0.0;
        self.open_time = 0.0;
        self.hold_edge = true;
        self.missed = false;
        self.squad = 0;
        self.pattern = 0;
        self.next_squad = 0.0;
        self.next_attack = 1.35 + (self.deck % 3) as f32 * 0.42;
        self.next_pickup = 8.0;
        self.plate = self.stage == 4 && !arena(self.deck);
        let riding = lift(self.stage, self.deck) > 0.0;
        self.locked = arena(self.deck) || self.plate || riding;
        self.progress = self.deck as f32 / FINAL as f32;
        self.pickups.clear();
        self.waves.clear();
        self.stripes.clear();
        if self.route[self.deck].checkpoint {
            self.checkpoint = self.deck / SECTION;
            self.player.hp = 100;
            self.saved_score = self.score;
            self.saved_kills = self.kills;
            self.emit(EventKind::Checkpoint, self.player.pos);
        }
        if self.deck == FINAL {
            self.phase = Phase::Rise;
            self.phase_time = 0.0;
            self.drones.clear();
            self.projectiles.clear();
            self.update_boss();
            self.emit(EventKind::Rise, self.player.pos);
        }
        self.platforms.clear();
        self.rebuild();
        if arena(self.deck) && self.deck != FINAL {
            self.spawn_squad();
            self.drop_capsule();
        } else if self.deck != FINAL {
            if riding {
                self.passage_attack();
            }
            if self.deck % SECTION == 4 || self.stage == 0 && self.deck == 1 {
                self.drop_capsule();
            }
            if self.deck % SECTION == 1 && self.deck > 1 {
                self.spawn_escort();
            }
        }
    }

    pub(super) fn drop_capsule(&mut self) {
        if !self.pickups.is_empty() {
            return;
        }
        let floor = self.floor();
        let flank = if self.player.pos.x > floor.center.x {
            -1.0
        } else {
            1.0
        };
        self.pickups
            .push(floor.center + Vec3::new(floor.width * 0.31 * flank, 1.0, 0.25));
    }

    fn surface(&self, index: usize) -> Platform {
        let mut surface = self.route[index];
        let active = index == self.deck;
        surface.active = true;
        let clock = self.time;
        let beat = index as f32 * 1.7;
        let height = lift(self.stage, index);
        surface.center.y += height
            * if active {
                smooth(self.encounter / 1.6)
            } else if index < self.deck {
                1.0
            } else {
                0.0
            };
        match self.stage {
            0 if !arena(index) => {
                surface.center.x += 0.52 * (clock * 1.45 + beat).sin();
                if active {
                    surface.center.z += smooth((self.open_time - 2.0) / 2.8) * 1.15;
                }
            }
            2 if !arena(index) => {
                surface.center.x += 0.8 * (clock * 1.1 + beat).sin();
            }
            3 if index != FINAL => {
                surface.center.z += 0.6 * ((clock * 1.2 + beat).sin() - beat.sin());
            }
            4 if index > self.deck && !arena(index - 1) => {
                let fold = if index == self.deck + 1 && !self.plate {
                    1.0 - smooth(self.open_time / 0.82)
                } else {
                    1.0
                };
                surface.center.y += fold * 4.6;
                surface.center.x += side(index) * fold * 2.8;
                surface.width *= 1.0 - 0.88 * fold;
            }
            5 if !arena(index) && height == 0.0 => {
                surface.center.y += 0.35 * (clock * 2.8 + beat).sin();
            }
            6 if !arena(index) => {
                surface.center.x += 0.85 * (clock * 0.87 + beat).sin();
                surface.center.y += 0.25 * (clock * 1.6 + beat).sin();
            }
            7 => {
                let pulse = (clock * 2.35 + beat).cos().max(0.0).powi(3);
                surface.width *= 1.0 - pulse * if arena(index) { 0.18 } else { 0.41 };
                if !arena(index) {
                    surface.center.x += 0.94 * (clock * 1.6 + beat).sin();
                }
            }
            _ => {}
        }
        surface
    }

    fn rebuild(&mut self) {
        let floor = self.surface(self.deck);
        if !self.platforms.is_empty() {
            let carry = floor.center - self.floor().center;
            if self.player.grounded {
                self.player.pos += carry;
            }
            for point in &mut self.pickups {
                *point += carry;
            }
            for stripe in &mut self.stripes {
                stripe.center += carry;
            }
            for wave in &mut self.waves {
                wave.pos += carry;
            }
        }
        self.platforms.clear();
        self.goal = floor.center;
        for index in self.deck.saturating_sub(1)..=(self.deck + 4).min(FINAL) {
            let mut surface = self.surface(index);
            if index == self.deck + 1 {
                let landing = surface.center + Vec3::Z * (surface.depth * 0.5 - 2.55);
                self.goal = landing;
                surface.mark = Some(landing);
            } else if index == self.deck {
                if self.plate {
                    surface.mark = Some(surface.center + Vec3::new(side(index) * 1.28, 0.0, -1.0));
                } else if self.stage == 2 && self.stripes.len() == 2 {
                    surface.mark = Some(Vec3::new(
                        self.gap_center(),
                        surface.center.y,
                        surface.center.z,
                    ));
                } else if self.stage == 6 && self.deck > 0 {
                    surface.mark = Some(surface.center + Vec3::Z * (surface.depth * 0.5 - 2.55));
                }
            }
            self.platforms.push(surface);
        }
        if self.plate {
            self.goal = self.floor().mark.unwrap_or(floor.center);
        }
        let tide = if self.locked {
            0.0
        } else {
            smooth((self.open_time - 2.5) / 2.3)
        };
        self.water = match self.stage {
            1 | 5 => Some(floor.center.y - 1.38 + tide * 1.68),
            _ => None,
        };
        self.wind = match self.stage {
            6 => Vec3::new(2.55 * (self.time * 0.95).sin(), 0.0, -5.1),
            7 => Vec3::new(2.15 * (self.time * 1.68).sin(), 0.0, -1.8),
            _ => Vec3::ZERO,
        };
    }

    pub(super) fn update_decks(&mut self) {
        if self.plate
            && self.player.grounded
            && self.player.pos.distance_squared(self.goal) < 1.35 * 1.35
        {
            self.plate = false;
            self.locked = false;
            self.player.spread = self.player.spread.max(4.0);
            self.emit(EventKind::Pickup, self.goal);
        }
        if self.locked && lift(self.stage, self.deck) > 0.0 && self.encounter >= 1.65 {
            self.locked = false;
        }
        if !self.locked {
            self.open_time += DT;
        }
        self.rebuild();
        if self.water.is_some_and(|height| self.player.pos.y < height) {
            self.hurt(15, self.player.pos);
        }
    }

    pub(super) fn gravity(&self) -> f32 {
        match self.stage {
            4 => 15.4,
            6 => 21.0,
            _ => 23.5,
        }
    }

    pub(super) fn move_player(&mut self, input: Input) {
        let floor = self.floor();
        if self.player.grounded {
            self.guarded_jump = false;
        }
        let closed = self.locked
            || self.guarded_jump
            || self.stage == 4 && !arena(self.deck) && self.open_time < 0.62;
        let gravity = self.gravity();
        let player = &mut self.player;
        let (sin_yaw, cos_yaw) = player.yaw.sin_cos();
        let lateral = input.strafe.clamp(-1.0, 1.0);
        let forward = input.forward.clamp(-1.0, 1.0);
        let movement = Vec3::new(
            lateral * cos_yaw + forward * sin_yaw,
            0.0,
            lateral * sin_yaw - forward * cos_yaw,
        )
        .clamp_length_max(1.0);
        let duck = if input.duck && player.grounded {
            1.0
        } else {
            0.0
        };
        player.duck += (duck - player.duck).clamp(-0.18, 0.18);
        if input.jump {
            self.jump_buffer = 0.16;
        }
        if player.grounded {
            self.coyote = 0.135;
        }
        if self.jump_buffer > 0.0 && self.coyote > 0.0 {
            self.coyote = 0.0;
            self.jump_buffer = 0.0;
            self.guarded_jump = closed;
            player.grounded = false;
            player.vel.y = if self.stage == 4 { 8.15 } else { 9.55 };
            self.events.push(Event {
                kind: EventKind::Jump,
                pos: player.pos,
            });
        }
        self.jump_buffer -= DT;
        self.coyote -= DT;
        let acceleration = if player.grounded { 62.0 } else { 33.0 };
        let desired = movement * SPEED * (1.0 - player.duck * 0.4);
        let planar = Vec3::new(player.vel.x, 0.0, player.vel.z);
        player.vel += (desired - planar).clamp_length_max(acceleration * DT);
        let start = player.pos;
        let drift = if player.grounded {
            Vec3::ZERO
        } else if closed {
            Vec3::X * self.wind.x
        } else {
            self.wind
        };
        player.pos += (player.vel + drift) * DT;
        if !player.grounded {
            player.vel.y -= gravity * DT;
        }
        if closed {
            self.hold_edge = true;
        } else if movement.z > -0.2 || !player.grounded || start.z > floor.front() + 0.8 {
            self.hold_edge = false;
        }
        if closed || player.grounded || player.pos.z >= floor.front() && !self.missed {
            let intended = player.pos;
            player.pos.x = floor.clamp_x(player.pos.x, 0.22);
            player.pos.z = player.pos.z.min(floor.center.z + floor.depth * 0.5 - 0.22);
            if closed || self.hold_edge {
                player.pos.z = player.pos.z.max(floor.front() + 0.18);
            }
            if intended.x != player.pos.x {
                player.vel.x = 0.0;
            }
            if intended.z != player.pos.z {
                player.vel.z = 0.0;
            }
        }
        if player.grounded && !floor.contains(player.pos, 0.12) {
            player.grounded = false;
        }
        if player.grounded {
            player.pos.y = floor.center.y;
            return;
        }
        if !closed && self.deck < FINAL {
            let target = self.platforms[usize::from(self.deck > 0) + 1];
            if target.contains(player.pos, 0.38)
                && player.vel.y <= 0.0
                && player.pos.y <= target.center.y
                && start.y >= target.center.y - 0.54
            {
                player.pos.x = target.clamp_x(player.pos.x, 0.25);
                player.pos.z = player
                    .pos
                    .z
                    .min(target.center.z + target.depth * 0.5 - 0.25);
                player.pos.y = target.center.y;
                player.vel.y = 0.0;
                player.grounded = true;
                self.deck += 1;
                let landing = player.pos;
                self.emit(EventKind::Land, landing);
                if self.stage == 6 && landing.distance(self.goal) < 1.95 {
                    self.award(250);
                    self.player.spread = (self.player.spread + 2.5).min(12.0);
                    self.emit(EventKind::Pickup, landing);
                }
                self.arrive();
                return;
            }
        }
        if player.vel.y <= 0.0
            && player.pos.y <= floor.center.y
            && floor.contains(player.pos, 0.12)
            && !self.missed
        {
            player.vel.y = 0.0;
            player.pos.y = floor.center.y;
            player.grounded = true;
            self.emit(EventKind::Land, self.player.pos);
        } else if player.pos.y < floor.center.y - 2.8 {
            player.pos = floor.center + Vec3::Z;
            player.vel = Vec3::ZERO;
            player.grounded = true;
            self.missed = false;
            self.hold_edge = true;
            self.open_time = 0.0;
            self.hurt(20, start);
        } else if player.pos.y < floor.center.y - 0.6 {
            self.missed = true;
        }
    }
}
