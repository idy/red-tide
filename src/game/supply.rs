use super::*;

#[derive(Debug)]
pub(super) struct Bounce {
    velocity: f32,
    landed: bool,
}

impl Game {
    fn supply_power(&self) -> Power {
        let sequence = if self.deck == FINAL {
            self.stage + (self.phase_time / 10.2) as usize
        } else {
            self.checkpoint
                + match self.deck % SECTION {
                    0 => 0,
                    1..=3 => 1,
                    _ => 2,
                }
        };
        [Power::Spread, Power::Rapid, Power::Laser][sequence % 3]
    }

    pub(super) fn send_courier(&mut self) {
        if self.courier.is_some() || !self.pickups.is_empty() {
            return;
        }
        self.courier = Some(Courier {
            pos: self.flight_path(0.0),
            power: self.supply_power(),
            age: 0.0,
        });
    }

    fn flight_path(&self, age: f32) -> Vec3 {
        let floor = self.floor();
        let pass = (age / 4.0) as usize;
        let time = age % 4.0;
        let flank = -side(pass + self.deck);
        let entry = 1.0 - smooth(time / 0.93);
        let exit = smooth((time - 2.25) / 1.75);
        let sweep = (exit - entry) * 7.1 + (time - 2.0) * 0.22;
        let altitude = 2.04 + 1.72 * (entry + exit) + 0.22 * (age * 3.1).sin();
        Vec3::new(
            self.player.pos.x + flank * sweep,
            floor.center.y + altitude,
            (floor.front() - 0.9 - (entry + exit) * 2.3)
                .clamp(self.player.pos.z - 11.5, self.player.pos.z - 5.5),
        )
    }

    pub(super) fn down_courier(&mut self) {
        let Some(courier) = self.courier.take() else {
            return;
        };
        self.pickup_power = courier.power;
        self.pickups.push(courier.pos);
        self.bounce = Some(Bounce {
            velocity: 0.85,
            landed: false,
        });
        self.emit(EventKind::Drop, courier.pos);
    }

    pub(super) fn drop_capsule(&mut self) {
        let floor = self.floor();
        let flank = if self.player.pos.x > floor.center.x {
            -1.0
        } else {
            1.0
        };
        self.pickup_power = self.supply_power();
        self.pickups
            .push(floor.center + Vec3::new(floor.width * 0.31 * flank, 1.0, 0.25));
    }

    pub(super) fn update_supply(&mut self) {
        if let Some(mut courier) = self.courier {
            courier.age += DT;
            courier.pos = self.flight_path(courier.age);
            self.courier = Some(courier);
        }
        let floor = self.floor();
        let (Some(bounce), Some(pos)) = (&mut self.bounce, self.pickups.first_mut()) else {
            return;
        };
        let player = self.player.pos;
        let mut target = player.with_y(pos.y);
        if !bounce.landed {
            target.x = floor.clamp_x(target.x + side(self.deck) * 0.65, 0.65);
            target.z = (target.z - 3.4).max(floor.front() + 0.65);
        }
        let speed = if bounce.landed { 6.7 } else { 18.5 };
        *pos += (target - *pos).clamp_length_max(speed * DT);
        pos.y += bounce.velocity * DT;
        bounce.velocity -= 23.0 * DT;
        let ground = floor.center.y + PICKUP_RADIUS;
        if pos.y <= ground {
            pos.y = ground;
            bounce.velocity = (-bounce.velocity * 0.53).max(1.65);
            bounce.landed = true;
        }
    }

    pub(super) fn collect(&mut self) {
        let torso = self.player.pos + Vec3::Y * 0.9;
        if self.bounce.as_ref().is_some_and(|bounce| !bounce.landed) {
            return;
        }
        if let Some(index) = self
            .pickups
            .iter()
            .position(|pos| pos.distance_squared(torso) < (PICKUP_RADIUS + 0.65).powi(2))
        {
            let pos = self.pickups.swap_remove(index);
            self.bounce = None;
            self.player.power = self.pickup_power;
            self.player.spread = (self.player.spread + 7.0).min(12.0);
            self.player.hp = (self.player.hp + 8).min(100);
            self.award(150);
            self.emit(EventKind::Pickup, pos);
        }
    }
}
