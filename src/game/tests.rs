use super::*;

fn event(game: &Game, kind: EventKind) -> bool {
    game.events.iter().any(|event| event.kind == kind)
}

fn idle(game: &mut Game, ticks: usize) {
    for _ in 0..ticks {
        game.step(Input::default());
    }
}

fn clear_start() -> Game {
    let mut game = Game::new(0, 0);
    game.drones.clear();
    game.squad = 3;
    idle(&mut game, 2);
    assert!(!game.locked);
    game
}

#[test]
fn camera_and_sticks_match_the_world_axes() {
    let mut game = Game::new(0, 0);
    assert_eq!(game.player.forward(), Vec3::NEG_Z);
    assert_eq!(game.player.eye().y, 1.65);
    assert_eq!(game.floor().center, Vec3::ZERO);
    let initial = game.player.pos;
    let movement = Input {
        forward: 1.0,
        strafe: 1.0,
        ..Input::default()
    };
    for _ in 0..12 {
        game.step(movement);
        assert!(game.player.vel.length() <= SPEED + 0.001);
    }
    assert!(game.player.pos.x > initial.x && game.player.pos.z < initial.z);
    let turn = Input {
        turn: 1.0,
        look: 1.0,
        ..Input::default()
    };
    game.step(turn);
    assert!(game.player.forward().x > 0.0 && game.player.forward().y > 0.0);
    for _ in 0..75 {
        game.step(turn);
    }
    assert!(game.player.yaw < -1.0);
    assert!(game.player.pitch <= 1.22);
    game.step(Input {
        snap: true,
        ..Input::default()
    });
    assert!(game.player.forward().z < -0.6);
}

#[test]
fn jumps_accept_late_and_buffered_presses_and_keep_view_level() {
    let mut game = clear_start();
    game.player.pos.z = game.floor().front() + 0.12;
    game.player.vel.z = -SPEED;
    let forward = Input {
        forward: 1.0,
        ..Input::default()
    };
    for _ in 0..5 {
        game.step(forward);
    }
    assert!(!game.player.grounded && game.player.vel.y < 0.0);
    game.step(Input {
        jump: true,
        ..forward
    });
    assert!(event(&game, EventKind::Jump));
    for _ in 0..43 {
        game.step(forward);
    }
    assert!(game.player.vel.y < 0.0);
    game.step(Input {
        jump: true,
        ..forward
    });
    assert!(!event(&game, EventKind::Jump));
    let mut landed = false;
    let mut second_jump = false;
    for _ in 0..12 {
        game.step(forward);
        landed |= event(&game, EventKind::Land);
        second_jump |= event(&game, EventKind::Jump);
    }
    assert!(landed && second_jump);
    assert_eq!(game.deck, 1);
    assert_eq!(game.player.pitch, 0.0);
    assert_eq!(game.player.hp, 100);
}

#[test]
fn a_dodge_stays_on_deck_when_the_exit_opens_mid_jump() {
    let mut game = Game::new(0, 0);
    game.player.pos.z = game.floor().front() + 0.5;
    let forward = Input {
        forward: 1.0,
        ..Input::default()
    };
    game.step(Input {
        jump: true,
        ..forward
    });
    game.drones.clear();
    game.squad = 3;
    for _ in 0..62 {
        game.step(forward);
    }
    assert!(game.player.grounded && !game.locked);
    assert_eq!(game.deck, 0);
    assert_eq!(game.player.vel, Vec3::ZERO);
    assert_eq!(game.player.hp, 100);
    game.step(Input {
        jump: true,
        ..forward
    });
    for _ in 0..55 {
        game.step(forward);
    }
    assert_eq!(game.deck, 1);
}

#[test]
fn a_missed_jump_returns_to_the_same_deck_without_a_free_clear() {
    let mut game = clear_start();
    game.player.pos.z = game.floor().front();
    game.player.vel.z = -SPEED;
    game.step(Input {
        forward: 1.0,
        ..Input::default()
    });
    idle(&mut game, 40);
    assert_eq!(game.deck, 0);
    assert!(game.player.grounded);
    assert_eq!(game.player.hp, 80);
    assert_eq!(game.player.pos, game.floor().center + Vec3::Z);
    assert!(!game.locked);
}

#[test]
fn rapid_fire_magnetism_precision_fan_and_combo() {
    let mut game = Game::new(0, 0);
    game.drones.truncate(2);
    game.courier = None;
    game.drop_capsule();
    let eye = game.player.eye();
    game.drones[0].pos = eye + Vec3::new(2.0, 0.0, -15.0);
    game.drones[1].pos = eye + Vec3::new(-3.2, 0.0, -15.0);
    game.shoot(true);
    assert_eq!(game.drones[0].hp, 10);
    assert_eq!(game.drones[1].hp, 12);
    assert_eq!(game.tracers.len(), 1);
    for _ in 0..6 {
        game.shoot(true);
    }
    assert_eq!(game.drones[0].hp, 10);
    game.drones[0].pos.x = 0.0;
    game.shoot(true);
    assert_eq!(game.drones[0].hp, 7);
    game.pickups[0] = eye - Vec3::Y * 0.6;
    game.collect();
    assert!(event(&game, EventKind::Pickup));
    assert!(game.pickups.is_empty());
    assert_eq!(game.player.spread, 7.0);
    for drone in &mut game.drones {
        drone.hp = 1;
    }
    game.tracers.clear();
    for _ in 0..7 {
        game.shoot(true);
    }
    assert!(game.drones.is_empty());
    assert_eq!(game.tracers.len(), 5);
    assert!(game.tracers[3].end.x < -18.0 && game.tracers[4].end.x > 18.0);
    assert_eq!(game.combo, 2);
    assert_eq!(game.kills, 2);
    assert_eq!(game.score, 450);
    game.hurt(20, eye);
    game.hurt(20, eye);
    assert_eq!(game.combo, 0);
    assert_eq!(game.player.hp, 80);
}

#[test]
fn opening_courier_crosses_the_reticle_and_bounces_to_the_player() {
    for stage in [0, 3, 6, 7] {
        for forward in [0.0, 1.0] {
            let mut game = Game::new(stage, 0);
            game.player.hp = 80;
            game.player.invulnerable = 2.1;
            assert_eq!(game.courier.unwrap().power, Power::Spread);
            let mut drops = 0;
            let mut lowest = f32::INFINITY;
            let mut bounced = false;
            for _ in 0..120 {
                game.step(Input {
                    fire: true,
                    forward,
                    ..Input::default()
                });
                if let Some(courier) = game.courier {
                    if let Some(runner) = game.drones.iter().find(|drone| drone.kind == 3) {
                        let bearing = |point: Vec3| aim_angles(point - game.player.eye()).0;
                        assert!((bearing(courier.pos) - bearing(runner.pos)).abs() > 0.26);
                    }
                }
                if let Some(drop) = game
                    .events
                    .iter()
                    .find(|event| event.kind == EventKind::Drop)
                {
                    assert!(game.courier.is_none());
                    assert_eq!(game.pickups, [drop.pos]);
                    assert_eq!(game.pickup_power, Power::Spread);
                    drops += 1;
                }
                if let Some(pos) = game.pickups.first() {
                    lowest = lowest.min(pos.y);
                    bounced |= pos.y > lowest + 0.12;
                }
                if event(&game, EventKind::Pickup) {
                    break;
                }
            }
            assert_eq!(drops, 1);
            assert!(
                event(&game, EventKind::Pickup),
                "stage {stage} forward {forward} {:?} {:?}",
                game.pickups,
                game.player.pos
            );
            assert!(game.pickups.is_empty());
            assert_eq!(game.player.hp, 88);
            assert_eq!(game.player.power, Power::Spread);
            assert_eq!(game.player.spread, 7.0);
            if forward == 0.0 {
                assert!(bounced);
            }
        }
    }
}

#[test]
fn power_cadence_and_piercing_do_not_multiply_individual_hits() {
    for (power, period, rays) in [
        (Power::Spread, 7, 5),
        (Power::Rapid, 3, 1),
        (Power::Laser, 10, 1),
    ] {
        let mut game = Game::new(0, 0);
        game.player.power = power;
        game.player.spread = 7.0;
        game.courier = None;
        let eye = game.player.eye();
        for (index, unit) in game.drones.iter_mut().enumerate() {
            unit.pos = eye - Vec3::Z * (8.0 + 6.0 * index as f32);
        }
        game.drones[2].pos.x = 5.0;
        game.shoot(true);
        assert_eq!(game.tracers.len(), rays);
        assert_eq!(
            game.drones[2].hp,
            if power == Power::Spread { 9 } else { 12 }
        );
        match power {
            Power::Laser => {
                assert_eq!(game.drones[0].hp, 5);
                assert_eq!(game.drones[1].hp, 5);
                assert!(game.tracers[0].end.z < game.drones[1].pos.z);
            }
            Power::Rapid => {
                assert_eq!(game.drones[0].hp, 10);
                assert_eq!(game.drones[1].hp, 12);
            }
            Power::Spread => {
                assert_eq!(game.drones[0].hp, 9);
                assert_eq!(game.drones[1].hp, 12);
            }
        }
        for _ in 1..period {
            game.shoot(true);
        }
        assert_eq!(game.tracers.len(), rays);
        game.shoot(true);
        assert_eq!(game.tracers.len(), rays * 2);
        if power == Power::Laser {
            assert_eq!(game.kills, 2);
            assert_eq!(game.drones.len(), 1);
        }
        game.player.spread = DT;
        game.cooldown = 0;
        game.tracers.clear();
        game.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(game.tracers.len(), 1);
        assert_eq!(game.cooldown, 7);
    }
}

#[test]
fn runner_pulses_are_horizontal_duckable_and_never_hit_from_behind() {
    for (duck, turn_away, hp) in [(false, false, 84), (true, false, 100), (false, true, 100)] {
        let mut game = Game::new(0, 0);
        game.courier = None;
        game.drones.retain(|unit| unit.kind == 3);
        game.drones[0].cooldown = 1.1;
        game.next_attack = 10.0;
        assert!((5.0..=10.0).contains(&game.player.eye().distance(game.drones[0].pos)));
        let start = game.drones[0].pos;
        let mut fired = false;
        for _ in 0..120 {
            game.step(Input {
                duck: fired && duck,
                ..Input::default()
            });
            let runner = game.drones[0];
            assert!((runner.pos.y - game.floor().center.y - 1.18).abs() < 0.001);
            assert!(runner.heading.is_finite());
            if event(&game, EventKind::EnemyShot) {
                assert!(!fired);
                fired = true;
                assert!(runner.pos.z > start.z + 2.0);
                assert!(runner.gait > 7.0);
                let shot = game.projectiles[0];
                assert_eq!(shot.pos.y, 1.62);
                assert_eq!(shot.vel.y, 0.0);
                if turn_away {
                    game.player.yaw = std::f32::consts::PI;
                }
            }
        }
        assert!(fired);
        assert_eq!(game.player.hp, hp);
    }
}

#[test]
fn walking_to_the_front_cannot_leave_a_required_runner_behind() {
    for stage in 0..8 {
        for checkpoint in 0..CHECKPOINTS - 1 {
            let mut game = Game::new(stage, checkpoint);
            let floor = game.floor();
            game.drones.clear();
            game.player.pos = floor.center + Vec3::Z * 3.;
            game.spawn_runner();
            assert_eq!(game.drones.len(), 1);
            for tick in 0..170 {
                game.player.pos.z = (game.player.pos.z - SPEED * DT).max(floor.front() + 0.18);
                game.update_drones();
                if tick > 150 {
                    assert!(
                        game.drones.is_empty(),
                        "stage {stage} checkpoint {checkpoint}"
                    )
                }
            }
        }
    }
}

#[test]
fn threats_off_camera_must_charge_again_before_shooting() {
    let mut game = Game::new(2, 0);
    game.drones.clear();
    game.spawn_drone(Vec3::new(0., 2., -14.), 0, 0);
    for _ in 0..150 {
        game.update_drones();
    }
    assert!(game.drones.iter().any(|drone| drone.charge > 0.0));
    game.player.yaw = std::f32::consts::PI;
    for _ in 0..300 {
        game.update_drones();
    }
    assert!(game.projectiles.is_empty());
    assert!(game.drones.iter().all(|drone| drone.charge == 0.0));
    game.player.yaw = 0.0;
    for _ in 0..40 {
        game.update_drones();
    }
    assert!(game.projectiles.is_empty());
    assert!(game.drones.iter().any(|drone| drone.charge > 0.0));
    for _ in 0..180 {
        game.update_drones();
    }
    assert!(!game.projectiles.is_empty());
    assert!(event(&game, EventKind::EnemyShot));
}

#[test]
fn wave_height_and_stripe_deadlines_matter() {
    for high in [true, false] {
        for defend in [true, false] {
            let mut game = Game::new(0, 4);
            game.waves.push(Wave {
                pos: game.player.pos - Vec3::Z * 4.0,
                width: 20.0,
                speed: 10.0,
                eta: 0.4,
                high,
                passed: false,
            });
            for tick in 0..33 {
                game.step(Input {
                    jump: defend && !high && tick == 0,
                    duck: defend && high,
                    ..Input::default()
                });
            }
            assert_eq!(game.player.hp, if defend { 100 } else { 84 });
            assert_eq!(game.score, if defend { 50 } else { 0 });
        }
    }
    let mut game = Game::new(0, 0);
    idle(&mut game, 90);
    assert_eq!(game.stripes.len(), 1);
    assert!(game.stripes[0].eta > 1.0);
    assert_eq!(game.player.hp, 100);
    idle(&mut game, 100);
    assert_eq!(game.player.hp, 84);
    assert!(game.player.hurt_flash > 0.0);
}

#[test]
fn checkpoint_retry_restores_bank_and_recreates_encounter() {
    let mut game = Game::new(0, 2);
    game.restore_score(7000, 28);
    let courier = game.courier.unwrap();
    let count = game.drones.len();
    for _ in 0..180 {
        game.step(game.autopilot());
        if event(&game, EventKind::Pickup) {
            break;
        }
    }
    assert!(event(&game, EventKind::Pickup));
    assert_eq!(game.player.power, courier.power);
    assert!(game.courier.is_none());
    assert!(game.score > 7000 && game.pickups.is_empty());
    for _ in 0..1800 {
        game.step(Input::default());
        if game.phase == Phase::Dead {
            break;
        }
    }
    assert!(event(&game, EventKind::Death));
    assert_eq!(game.phase_time, 0.0);
    idle(&mut game, 60);
    assert!(game.events.is_empty());
    assert!(game.phase_time > 0.95);
    game.retry();
    assert_eq!(game.phase, Phase::Run);
    assert_eq!(game.checkpoint, 2);
    assert_eq!(game.score, 7000);
    assert_eq!(game.kills, 28);
    assert_eq!(game.drones.len(), count);
    assert!(game.pickups.is_empty() && game.bounce.is_none());
    assert_eq!(game.courier.unwrap().pos, courier.pos);
    assert_eq!(game.courier.unwrap().power, courier.power);
    assert_eq!(game.player.hp, 100);
    assert_eq!(game.player.spread, 0.0);
    assert!(game.stripes.is_empty() && game.waves.is_empty() && game.projectiles.is_empty());
}

#[test]
fn revive_restores_the_fight_without_replaying_the_checkpoint() {
    for checkpoint in [2, 4] {
        let mut game = Game::new(0, checkpoint);
        game.restore_score(7000, 28);
        if checkpoint == 4 {
            idle(&mut game, 260);
            assert_eq!(game.phase, Phase::Boss);
            game.boss.as_mut().unwrap().hp = 490;
        } else {
            idle(&mut game, 35);
            assert_eq!(game.phase, Phase::Run);
            game.drones[0].hp = 4;
        }
        let phase = game.phase;
        let time = game.phase_time;
        let encounter = game.encounter;
        let squad = game.squad;
        let drones = |game: &Game| {
            game.drones
                .iter()
                .map(|unit| (unit.kind, unit.pos, unit.hp))
                .collect::<Vec<_>>()
        };
        let survivors = drones(&game);
        let core = game.boss.map(|boss| (boss.pos, boss.hp));
        game.award(200);
        game.kills += 1;
        game.player.spread = 6.0;
        game.player.grounded = false;
        game.player.vel = Vec3::Y * 4.0;
        game.projectiles.push(Projectile {
            pos: game.player.eye(),
            vel: Vec3::X,
            radius: 0.2,
        });
        game.passage_attack();
        game.hurt(100, game.player.pos);
        assert_eq!(game.phase, Phase::Dead);
        assert_eq!(game.phase_time, 0.0);
        idle(&mut game, 33);
        assert!(game.phase_time > 0.54);
        game.revive();
        assert_eq!(game.phase, phase);
        assert_eq!(game.phase_time, time);
        assert_eq!(game.encounter, encounter);
        assert_eq!(game.squad, squad);
        assert_eq!(game.checkpoint, checkpoint);
        assert_eq!(game.deck, checkpoint * SECTION);
        assert_eq!(game.score, 7200);
        assert_eq!(game.kills, 29);
        assert_eq!(drones(&game), survivors);
        assert_eq!(game.boss.map(|boss| (boss.pos, boss.hp)), core);
        assert!(
            game.events.is_empty()
                && game.stripes.is_empty()
                && game.waves.is_empty()
                && game.projectiles.is_empty()
        );
        assert_eq!(game.player.pos, game.floor().center);
        assert!(game.player.grounded);
        assert_eq!(game.player.vel, Vec3::ZERO);
        assert_eq!(game.player.hp, 100);
        assert_eq!(game.player.spread, 0.0);
        assert_eq!(game.player.invulnerable, 2.0);
        game.hurt(100, game.player.pos);
        assert_eq!(game.player.hp, 100);
        game.step(game.autopilot());
        assert_eq!(game.phase_time, time + DT);
        game.revive();
        assert_eq!(game.phase_time, time + DT);
        game.retry();
        assert_eq!(game.score, 7000);
        assert_eq!(game.kills, 28);
    }
}

#[test]
fn barrier_waits_for_every_survivor_and_breaks_once_at_the_emitter() {
    let mut game = Game::new(0, 0);
    game.deck = 5;
    game.player.pos = game.route[5].center + Vec3::Z * 3.0;
    game.arrive();
    game.squad = 4;
    game.next_squad = 0.0;
    game.drones.truncate(1);
    game.direct();
    assert_eq!(game.squad, 4);
    assert_ne!(game.drones[0].kind, 4);
    game.drones.clear();
    game.courier = None;
    game.direct();
    assert_eq!(game.squad, 5);
    assert_eq!(game.drones.len(), 1);
    let floor = game.floor();
    let gate = floor.center + Vec3::new(0.0, 1.9, -floor.depth * 0.5 - 3.3);
    assert_eq!(game.drones[0].kind, 4);
    assert_eq!(game.drones[0].pos, gate);
    game.player.yaw = 1.5;
    game.next_attack = 0.1;
    let mut hits = 0;
    let mut warnings = 0;
    for _ in 0..120 {
        game.step(Input {
            fire: true,
            snap: true,
            ..Input::default()
        });
        warnings += usize::from(event(&game, EventKind::Warning));
        if event(&game, EventKind::Breach) {
            break;
        }
        hits += usize::from(event(&game, EventKind::Hit));
        assert_eq!(game.drones[0].pos, gate);
        assert_eq!(game.drones[0].charge, 0.0);
        assert!(game.locked && game.drones[0].age > 0.0);
    }
    assert_eq!(warnings, 1);
    assert_eq!(hits, 11);
    for kind in [EventKind::Kill, EventKind::Breach] {
        assert_eq!(
            game.events
                .iter()
                .filter(|event| event.kind == kind && event.pos == gate)
                .count(),
            1
        );
    }
    assert_eq!(game.kills, 1);
    assert_eq!(game.score, 1100);
    assert!(game.drones.is_empty());
    idle(&mut game, 1);
    assert!(!game.locked);
    assert!(event(&game, EventKind::Pulse));
    idle(&mut game, 1);
    assert!(game.events.is_empty());
}

#[test]
fn previews_are_ready_to_draw_and_do_not_replay_sound() {
    for stage in 0..8 {
        let swarm = Game::preview(stage, false);
        let boss = Game::preview(stage, true);
        assert!(swarm.events.is_empty() && boss.events.is_empty());
        assert_eq!(swarm.phase, Phase::Run);
        assert!(swarm.hint().is_some() || !swarm.drones.is_empty());
        assert_eq!(boss.phase, Phase::Boss);
        let core = boss.boss.unwrap();
        assert_eq!(core.rise, 1.0);
        assert!(core.exposed && core.hp > 0);
        assert_eq!(core.twin.is_some(), stage == 4);
    }
}

#[test]
fn stage_mechanics_change_actual_crossings() {
    let mut train = Game::new(0, 0);
    let mut city = Game::new(1, 0);
    let mut shaft = Game::new(2, 0);
    let mut mine = Game::new(3, 0);
    let mut lab = Game::new(4, 0);
    let mut foundry = Game::new(5, 0);
    let mut fleet = Game::new(6, 0);
    let mut planet = Game::new(7, 0);
    for game in [
        &mut train,
        &mut city,
        &mut shaft,
        &mut mine,
        &mut lab,
        &mut foundry,
        &mut fleet,
        &mut planet,
    ] {
        for _ in 0..1200 {
            game.step(game.autopilot());
            if game.deck == 1 {
                break;
            }
        }
        assert_eq!(game.deck, 1);
    }
    assert!(train.replace_floor(1));
    assert!(train.hint().is_some());
    idle(&mut city, 300);
    assert!(city.water.unwrap() > city.player.pos.y);
    assert!(city.player.hp < 100);
    let street = shaft.player.pos.y;
    idle(&mut shaft, 100);
    assert!(shaft.player.pos.y > street + 2.5);
    assert!(shaft.climb.fall.is_some());
    assert!((mine.goal.x - mine.floor().center.x).abs() > 6.);
    assert!(mine.convoy.ploughs.iter().any(Option::is_some));
    assert!(lab.plate && lab.locked);
    let folded = lab.destination();
    lab.player.pos = lab.goal;
    idle(&mut lab, 60);
    assert!(!lab.plate && !lab.locked);
    assert!(lab.destination().width > folded.width * 4.);
    assert!(lab.destination().center.y < folded.center.y - 4.);
    assert!(foundry.climb.jets.iter().any(|jet| jet.high));
    assert!(foundry.climb.jets.iter().any(|jet| !jet.high));
    assert!(fleet.wind.z < -4.);
    assert!(fleet.destination().mark.is_some());
    assert!(convoy::presses(&fleet, fleet.floor()).next().is_some());
    let mut narrowest = planet.floor().width;
    for _ in 0..180 {
        planet.step(Input::default());
        narrowest = narrowest.min(planet.floor().width);
    }
    assert!(narrowest < 4.);
}

#[test]
fn autopilot_replays_identically() {
    let mut first = Game::new(3, 2);
    let mut second = Game::new(3, 2);
    for _ in 0..3600 {
        let input = first.autopilot();
        assert_eq!(input, second.autopilot());
        first.step(input);
        second.step(input);
        assert_eq!(first.player.pos, second.player.pos);
        assert_eq!(first.score, second.score);
        assert_eq!(first.events.len(), second.events.len());
    }
    assert!(first.checkpoint > 2);
}

#[test]
fn controller_finishes_every_stage_and_checkpoint() {
    for stage in 0..8 {
        for checkpoint in 0..CHECKPOINTS {
            let mut game = Game::new(stage, checkpoint);
            let mut crossings = 0;
            let mut pickups = 0;
            let mut warnings = 0;
            let mut greatest_combo = 0;
            let mut breaches = 0;
            let mut powers = [false; 3];
            let mut empty_ticks = 0;
            let mut previous = game.deck;
            for _ in 0..60 * 360 {
                let input = game.autopilot();
                assert!(
                    [input.strafe, input.forward, input.turn, input.look]
                        .iter()
                        .all(|axis| (-1.0..=1.0).contains(axis)),
                    "stage {stage} deck {} input {input:?}",
                    game.deck
                );
                game.step(input);
                assert!(game.player.pos.is_finite() && game.player.forward().is_finite());
                assert!(
                    game.platforms.len() <= 6
                        && game.drones.len() <= 10
                        && game.projectiles.len() < 24
                );
                assert!(game.deck == previous || game.deck == previous + 1);
                if game.locked
                    && game.phase == Phase::Run
                    && route::arena(game.deck)
                    && game.drones.is_empty()
                    && game.hint().is_none()
                {
                    empty_ticks += 1;
                    assert!(empty_ticks < 90);
                } else {
                    empty_ticks = 0;
                }
                let floor = game.floor();
                let mut runners = 0;
                for unit in &game.drones {
                    if unit.kind == 3 {
                        runners += 1;
                        assert!((unit.pos.y - floor.center.y - 1.18).abs() < 0.001);
                        assert!((unit.pos.x - floor.center.x).abs() < floor.width * 0.5);
                        assert!((unit.pos.z - floor.center.z).abs() < floor.depth * 0.5);
                    } else if unit.kind == 4 {
                        assert_eq!(game.drones.len(), 1);
                        assert_eq!(game.deck % SECTION, 5);
                    }
                }
                assert!(runners <= 2);
                if event(&game, EventKind::Drop) {
                    powers[game.pickup_power as usize] = true;
                }
                breaches += usize::from(event(&game, EventKind::Breach));
                previous = game.deck;
                crossings += usize::from(event(&game, EventKind::Checkpoint));
                pickups += usize::from(event(&game, EventKind::Pickup));
                warnings += usize::from(event(&game, EventKind::Warning));
                greatest_combo = greatest_combo.max(game.combo);
                if matches!(game.phase, Phase::Clear | Phase::Dead) {
                    break;
                }
            }
            assert_eq!(
                game.phase,
                Phase::Clear,
                "stage {stage} start {checkpoint} deck {} time {}",
                game.deck,
                game.time
            );
            assert!(event(&game, EventKind::Clear));
            assert_eq!(game.phase_time, 0.0);
            assert_eq!(game.boss.unwrap().hp, 0);
            assert_eq!(game.progress, 1.0);
            assert_eq!(crossings, CHECKPOINTS - 1 - checkpoint);
            let gates = match stage {
                1 | 4 => usize::from(checkpoint <= 2),
                7 => 0,
                _ => CHECKPOINTS - 1 - checkpoint,
            };
            assert_eq!(breaches, gates);
            assert_eq!(game.surge, 2);
            assert_eq!(powers, [true; 3]);
            assert!(pickups > 0 && warnings > 0);
            if checkpoint == 0 {
                assert!((175.0..=350.0).contains(&game.time));
                let minimum_kills = [150, 85, 55, 85, 70, 58, 90, 140][stage];
                assert!(greatest_combo >= 6 && game.kills >= minimum_kills);
                println!(
                    "stage {stage} {:.1}s, {} kills, {} points",
                    game.time, game.kills, game.score
                );
            }
            let score = game.score;
            idle(&mut game, 45);
            assert!(game.events.is_empty() && game.phase_time > 0.7 && game.score == score);
        }
    }
}
