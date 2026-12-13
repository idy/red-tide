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
    assert_eq!(game.tracers.len(), 3);
    assert_eq!(game.combo, 2);
    assert_eq!(game.kills, 2);
    assert_eq!(game.score, 450);
    game.hurt(20, eye);
    game.hurt(20, eye);
    assert_eq!(game.combo, 0);
    assert_eq!(game.player.hp, 80);
}

#[test]
fn threats_off_camera_must_charge_again_before_shooting() {
    let mut game = Game::new(2, 0);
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
    let positions = game.pickups.clone();
    let count = game.drones.len();
    game.player.pos = positions[0] - Vec3::Y;
    game.step(Input {
        fire: true,
        ..Input::default()
    });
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
    assert_eq!(game.pickups, positions);
    assert_eq!(game.player.hp, 100);
    assert_eq!(game.player.spread, 0.0);
    assert!(game.stripes.is_empty() && game.waves.is_empty() && game.projectiles.is_empty());
}

#[test]
fn previews_are_ready_to_draw_and_do_not_replay_sound() {
    for stage in 0..8 {
        let swarm = Game::preview(stage, false);
        let boss = Game::preview(stage, true);
        assert!(swarm.events.is_empty() && boss.events.is_empty());
        assert!(swarm.drones.len() >= 5);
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
    let car = train.floor().center;
    idle(&mut train, 300);
    assert!(train.floor().center.z > car.z + 1.0);
    assert!(city.goal.y > city.player.pos.y);
    idle(&mut city, 300);
    assert!(city.water.unwrap() > city.player.pos.y);
    assert!(city.player.hp < 100);
    assert_eq!(shaft.stripes.len(), 2);
    let street = shaft.player.pos.y;
    idle(&mut shaft, 100);
    assert!(shaft.player.pos.y > street + 2.5);
    assert!((mine.goal.x - mine.floor().center.x).abs() > 6.0);
    assert!(lab.plate && lab.locked);
    let folded = lab.destination();
    lab.player.pos = lab.goal;
    idle(&mut lab, 60);
    assert!(!lab.plate && !lab.locked);
    assert!(lab.destination().width > folded.width * 4.0);
    assert!(lab.destination().center.y < folded.center.y - 4.0);
    for _ in 0..240 {
        foundry.step(foundry.autopilot());
        if foundry.deck == 2 {
            break;
        }
    }
    assert_eq!(foundry.deck, 2);
    assert_eq!(foundry.stripes.len(), 1);
    let mold = foundry.player.pos.y;
    idle(&mut foundry, 100);
    assert!(foundry.player.pos.y > mold + 3.0);
    assert!(fleet.wind.z < -4.0);
    assert!(fleet.destination().mark.is_some());
    let mut narrowest = planet.floor().width;
    for _ in 0..180 {
        planet.step(Input::default());
        narrowest = narrowest.min(planet.floor().width);
    }
    assert!(narrowest < 4.0);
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
            let mut previous = game.deck;
            for _ in 0..60 * 360 {
                let input = game.autopilot();
                assert!([input.strafe, input.forward, input.turn, input.look]
                    .iter()
                    .all(|axis| (-1.0..=1.0).contains(axis)));
                game.step(input);
                assert!(game.player.pos.is_finite() && game.player.forward().is_finite());
                assert!(
                    game.platforms.len() <= 6
                        && game.drones.len() <= 10
                        && game.projectiles.len() < 24
                );
                assert!(game.deck == previous || game.deck == previous + 1);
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
            assert!(pickups > 0 && warnings > 0);
            if checkpoint == 0 {
                assert!((220.0..=350.0).contains(&game.time));
                assert!(greatest_combo >= 6 && game.kills > 95);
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
