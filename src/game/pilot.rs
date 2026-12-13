use super::*;

fn stick(amount: f32) -> f32 {
    amount.signum() * amount.abs().min(1.0).sqrt()
}

impl Game {
    pub(super) fn pilot_input(&self) -> Input {
        if matches!(self.phase, Phase::Dead | Phase::Clear) {
            return Input::default();
        }
        let floor = self.floor();
        let pos = self.player.pos;
        let eye = self.player.eye();
        let view = self.player.forward();
        let mut input = Input::default();
        let fighting = self.locked && route::arena(self.deck);
        let mut aim = self.goal + Vec3::Y;
        let mut destination = self.goal;
        if fighting {
            let target = self.drones.iter().min_by(|first, second| {
                let error = |drone: &Drone| {
                    (drone.pos - eye).normalize_or_zero().distance_squared(view)
                        - drone.charge * 0.015
                };
                error(first).total_cmp(&error(second))
            });
            aim = target.map_or_else(
                || {
                    self.boss
                        .map_or(floor.center - Vec3::Z * 14.0 + Vec3::Y * 2.3, |boss| {
                            boss.pos
                        })
                },
                |drone| drone.pos,
            );
            input.fire = target.is_some_and(|unit| unit.age >= 0.22)
                || self.boss.is_some_and(|boss| boss.exposed);
            destination =
                floor.center + Vec3::new((self.time * 1.36).sin() * floor.width * 0.31, 0.0, 1.5);
            if let Some(courier) = self.courier {
                if courier.age > 0.58 {
                    aim = courier.pos;
                    input.fire = true;
                } else if self.deck == 0 {
                    aim = floor.center - Vec3::Z * 10.0 + Vec3::Y * 2.0;
                    input.fire = false;
                }
            }
            if self.courier.is_some() || self.bounce.is_some() {
                destination = floor.center + Vec3::Z * 2.8;
            }
            if self.player.grounded
                && self.projectiles.iter().any(|shot| {
                    let delta = pos - shot.pos;
                    let time = delta.dot(shot.vel) / shot.vel.length_squared().max(0.01);
                    shot.vel.y == 0.0
                        && (0.0..0.44).contains(&time)
                        && (delta - shot.vel * time).with_y(0.0).length_squared() < 1.0
                })
            {
                input.duck = true;
            }
            if let Some(wave) = self.waves.iter().find(|wave| !wave.passed) {
                if wave.eta < 0.48 {
                    input.duck = wave.high;
                    input.jump = !wave.high && self.player.grounded;
                    destination.z = pos.z;
                }
            }
        } else if !self.plate && self.deck < FINAL {
            let next = self.destination();
            let launch = floor.clamp_x(next.center.x, 0.58);
            let edge = pos.z - floor.front();
            let lined_up = (launch - pos.x).abs() < 0.74;
            let ready = !self.locked && (self.stage != 4 || self.open_time > 0.85);
            let threshold = match self.stage {
                3 => 1.08,
                6 => 1.85,
                7 => 1.76,
                _ => 1.62,
            };
            if edge > 5.5 {
                if let Some(unit) = self
                    .drones
                    .iter()
                    .filter(|drone| drone.pos.z < pos.z - 3.0)
                    .min_by(|first, second| {
                        first
                            .pos
                            .distance_squared(eye)
                            .total_cmp(&second.pos.distance_squared(eye))
                    })
                {
                    aim = unit.pos;
                    input.fire = true;
                }
            }
            if self.player.grounded {
                input.jump = edge < threshold && lined_up && ready;
                if !input.jump {
                    destination.x = launch;
                    destination.z = if !lined_up || !ready {
                        floor.front() + 1.35
                    } else {
                        floor.front() - 2.0
                    };
                }
            }
        }
        if let Some(stripe) = self.stripes.first().filter(|stripe| stripe.eta > 0.0) {
            if stripe.depth < floor.depth - 0.5 {
                destination.z = stripe.center.z
                    + if stripe.center.z > floor.center.z {
                        -3.1
                    } else {
                        3.1
                    };
            } else if self.stripes.len() == 2 {
                destination.x = self.gap_center();
            } else {
                destination.x = stripe.center.x
                    + if stripe.center.x > floor.center.x {
                        -3.45
                    } else {
                        3.45
                    };
            }
            destination.x = floor.clamp_x(destination.x, 0.6);
        }
        let (yaw, pitch) = aim_angles(aim - eye);
        let yaw_error = angle_delta(yaw, self.player.yaw);
        let pitch_error = pitch.clamp(-0.42, 0.65) - self.player.pitch;
        input.turn = stick(yaw_error * 2.8);
        input.look = stick(pitch_error * 4.3);
        let delta = destination - pos;
        let direction = (Vec3::new(delta.x, 0.0, delta.z) * 0.68).clamp_length_max(1.0);
        let (sine, cosine) = self.player.yaw.sin_cos();
        input.forward = (direction.x * sine - direction.z * cosine).clamp(-1.0, 1.0);
        input.strafe = (direction.x * cosine + direction.z * sine).clamp(-1.0, 1.0);
        input
    }
}
