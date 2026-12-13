use super::*;
use std::{env, ffi::CString, path::PathBuf, time::Instant};

pub enum Review {
    #[cfg(not(feature = "gizlet-os"))]
    Film(PathBuf),
    Capture(PathBuf),
    Bench(usize),
    Replay,
}

impl Review {
    pub fn from_env() -> Option<Self> {
        #[cfg(not(feature = "gizlet-os"))]
        if let Some(path) = env::var_os("RED_TIDE_FILM") {
            return Some(Self::Film(path.into()));
        }
        if env::var_os("RED_TIDE_REPLAY").is_some() {
            return Some(Self::Replay);
        }
        if let Ok(value) = env::var("RED_TIDE_BENCH") {
            return Some(Self::Bench(value.parse::<usize>().unwrap_or(180).max(60)));
        }
        env::var_os("RED_TIDE_CAPTURE").map(|path| Self::Capture(path.into()))
    }
    pub unsafe fn execute(self, app: &mut App) {
        match self {
            #[cfg(not(feature = "gizlet-os"))]
            Self::Film(directory) => record(app, directory).expect("capture failed"),
            Self::Capture(directory) => {
                std::fs::create_dir_all(&directory).unwrap();
                let shot = |app: &mut App, name: &str| {
                    let cost = app.draw();
                    rl::rlDrawRenderBatchActive();
                    let image = rl::LoadImageFromScreen();
                    let file =
                        CString::new(directory.join(format!("{name}.png")).to_str().unwrap())
                            .unwrap();
                    assert!(rl::ExportImage(image, file.as_ptr()));
                    rl::UnloadImage(image);
                    rl::EndDrawing();
                    println!(
                        "frame {name}: {} triangles, {} mesh draws",
                        cost.tris, cost.draws
                    );
                };
                app.client.motion.seconds = 2.2;
                app.client.panel_time = 0.;
                shot(app, "intro");
                app.client.panel_time = 2.;
                for (page, name) in [
                    (Page::Title, "pilot"),
                    (Page::Controls, "manual"),
                    (Page::Map, "map"),
                    (Page::Pause, "pause"),
                ] {
                    app.client.page = page;
                    shot(app, name);
                }
                app.client.page = Page::Play;
                for tick in 0..400 {
                    let game = &mut app.client.game;
                    game.step(game.autopilot());
                    app.client.motion.tick(game::DT);
                    for event in &game.events {
                        app.client.motion.effect(event.kind, event.pos);
                    }
                    if [49, 88, 181, 242, 368].contains(&tick) {
                        shot(app, &format!("fight-{tick}"))
                    }
                }
                app.client.motion = scene::Motion::default();
                app.client.motion.seconds = 2.2;
                for stage in 0..8 {
                    for boss in [false, true] {
                        app.client.game = Game::preview(stage, boss);
                        app.client.motion.recoil = app.client.game.player.muzzle;
                        shot(
                            app,
                            &format!(
                                "stage-{}-{}",
                                stage + 1,
                                if boss { "boss" } else { "route" }
                            ),
                        );
                    }
                }
            }
            Self::Bench(frames) => {
                app.client.page = Page::Play;
                for stage in 0..8 {
                    for boss in [false, true] {
                        app.client.game = Game::preview(stage, boss);
                        let mut times = Vec::with_capacity(frames);
                        let mut peak = Cost::default();
                        for tick in 0..frames + 60 {
                            let start = Instant::now();
                            app.client.motion.tick(game::DT);
                            app.client.game.player.yaw = (tick as f32 * 0.036).sin() * 0.87;
                            let cost = app.draw();
                            rl::EndDrawing();
                            if tick >= 60 {
                                times.push(start.elapsed().as_secs_f64() * 1e3);
                                peak.draws = peak.draws.max(cost.draws);
                                peak.tris = peak.tris.max(cost.tris);
                            }
                        }
                        times.sort_by(f64::total_cmp);
                        println!("profile stage={} boss={boss} avg={:.2}ms p95={:.2}ms max={:.2}ms tris={} draws={}",stage+1,
                            times.iter().sum::<f64>()/frames as f64,times[frames*95/100],times[frames-1],peak.tris,peak.draws);
                    }
                }
            }
            Self::Replay => {
                app.client.page = Page::Play;
                for stage in 0..8 {
                    let mut game = Game::new(stage, 0);
                    let mut retries = 0;
                    for tick in 0..60 * 720 {
                        game.step(game.autopilot());
                        if tick % 180 == 0 {
                            std::mem::swap(&mut game, &mut app.client.game);
                            app.draw();
                            rl::EndDrawing();
                            std::mem::swap(&mut game, &mut app.client.game);
                        }
                        if game.phase == game::Phase::Clear {
                            break;
                        }
                        if game.phase == game::Phase::Dead {
                            game.retry();
                            retries += 1
                        }
                    }
                    println!(
                        "replay stage={} {:?} time={:.1} retries={} score={} kills={}",
                        stage + 1,
                        game.phase,
                        game.time,
                        retries,
                        game.score,
                        game.kills
                    );
                    assert_eq!(game.phase, game::Phase::Clear);
                }
            }
        }
    }
}

#[cfg(not(feature = "gizlet-os"))]
unsafe fn record(app: &mut App, directory: PathBuf) -> std::io::Result<()> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    std::fs::create_dir_all(&directory)?;
    let width = rl::GetScreenWidth();
    let height = rl::GetScreenHeight();
    let mut events = std::fs::File::create(directory.join("events.txt"))?;
    let mut encoder = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
            &format!("{width}x{height}"),
            "-framerate",
            "60",
            "-i",
            "pipe:0",
            "-vf",
            "scale=out_color_matrix=bt709,format=yuv420p",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-threads",
            "5",
            "-crf",
            "16",
        ])
        .arg(directory.join("picture.mp4"))
        .stdin(Stdio::piped())
        .spawn()?;
    let mut stream = encoder.stdin.take().unwrap();
    let mut frame_index = 0;
    let mut capture = |app: &mut App| -> std::io::Result<()> {
        app.draw();
        rl::rlDrawRenderBatchActive();
        let frame = rl::LoadImageFromScreen();
        assert_eq!(
            (frame.width, frame.height, frame.format),
            (width, height, 7)
        );
        let pixels =
            std::slice::from_raw_parts(frame.data.cast::<u8>(), (width * height * 4) as usize);
        let result = stream.write_all(pixels);
        rl::UnloadImage(frame);
        rl::EndDrawing();
        result
    };
    writeln!(events, "0 TRACK:title")?;
    for _ in 0..210 {
        app.client.motion.tick(game::DT);
        app.client.panel_time += game::DT;
        capture(app)?;
        frame_index += 1;
    }
    let segments = [
        (0, 0, 0, 17, "train"),
        (0, 4, 0, 10, "boss"),
        (1, 0, 9, 7, "city"),
        (2, 0, 9, 7, "elevator"),
        (3, 4, 2, 6, "mine"),
        (4, 4, 4, 6, "lab"),
        (5, 0, 8, 7, "foundry"),
        (6, 0, 9, 7, "fleet"),
        (7, 4, 0, 9, "boss"),
    ];
    for (stage, checkpoint, offset, seconds, music) in segments {
        let final_stage = stage == 7;
        let mut skip = offset * 60;
        if final_stage {
            let mut trial = Game::new(stage, checkpoint);
            let mut frames = 0;
            while trial.phase != game::Phase::Clear && frames < 120 * 60 {
                trial.step(trial.autopilot());
                frames += 1;
            }
            assert_eq!(trial.phase, game::Phase::Clear);
            skip = frames - seconds * 60;
        }
        app.client.page = Page::Play;
        app.client.motion = scene::Motion::default();
        app.client.game = Game::new(stage, checkpoint);
        writeln!(events, "{frame_index} TRACK:{music}")?;
        if frame_index == 210 {
            writeln!(events, "{frame_index} Confirm")?;
        }
        for tick in 0..skip + seconds * 60 + if final_stage { 186 } else { 0 } {
            let game = &mut app.client.game;
            app.client.motion.tick(game::DT);
            game.step(game.autopilot());
            for event in &game.events {
                if tick >= skip {
                    writeln!(events, "{frame_index} {:?}", event.kind)?;
                }
                app.client.motion.effect(event.kind, event.pos);
            }
            if tick < skip {
                continue;
            }
            if game.phase == game::Phase::Clear
                && game.phase_time > 0.68
                && app.client.page != Page::Result
            {
                app.client.page = Page::Result;
                writeln!(events, "{frame_index} TRACK:victory")?;
            }
            capture(app)?;
            frame_index += 1;
        }
    }
    writeln!(events, "{frame_index} END")?;
    drop(stream);
    assert!(encoder.wait()?.success());
    Ok(())
}
