use crate::{
    audio::{Audio, Cue},
    game::{EventKind, Game, Input, Phase, Power, DT},
    profile::Profile,
    scene::Motion,
};
use gizlet_device_input::{Button::*, Frame, Input as Device, InputConfig};
use raylib_sys as rl;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    Map,
    Controls,
    Play,
    Pause,
    Result,
    Demo,
}
pub struct Client {
    pub game: Game,
    pub page: Page,
    pub profile: Profile,
    pub cursor: usize,
    pub choice: usize,
    pub motion: Motion,
    pub running: bool,
    pub auto_run: bool,
    pub panel_time: f32,
    pub lives: u8,
    pub bonus: bool,
    code_progress: usize,
    audio: Option<Audio>,
    pad: Device,
    previous: u32,
    remaining: f32,
    jump: bool,
    snap: bool,
    return_to: Page,
}

impl Client {
    pub fn new(quiet: bool) -> Self {
        let profile = if quiet {
            Profile::default()
        } else {
            Profile::read()
        };
        Self {
            game: Game::new(profile.stage, profile.checkpoint),
            page: Page::Title,
            choice: profile.stage,
            profile,
            motion: Motion::default(),
            cursor: 0,
            remaining: 0.,
            previous: 0,
            running: true,
            auto_run: false,
            panel_time: 0.,
            lives: 3,
            bonus: false,
            code_progress: 0,
            jump: false,
            snap: false,
            pad: Device::new(InputConfig::load()),
            audio: (!quiet).then(Audio::new),
            return_to: Page::Title,
        }
    }
    fn show(&mut self, page: Page) {
        self.cursor = 0;
        self.code_progress = 0;
        self.panel_time = if page == Page::Title { 1.5 } else { 0. };
        self.page = page;
        self.remaining = 0.;
        self.jump = false;
        self.snap = false;
        self.pad.stop_rumble();
    }
    fn cue(&mut self, cue: Cue) {
        if self.profile.sound {
            if let Some(audio) = &mut self.audio {
                audio.play(cue)
            }
        }
    }
    fn save(&mut self) {
        let game = &self.game;
        self.profile.stage = game.stage;
        self.profile.checkpoint = game.checkpoint;
        self.profile.score = game.score;
        self.profile.kills = game.kills;
        self.profile.store();
    }
    fn launch(&mut self) {
        self.lives = if self.bonus { 30 } else { 3 };
        self.motion = Motion::default();
        self.auto_run = false;
        self.show(Page::Play);
        if self.profile.sound {
            if let Some(audio) = &mut self.audio {
                audio.stage_start()
            }
        }
    }
    fn enter(&mut self, stage: usize, resume: bool) {
        self.game = Game::new(stage, if resume { self.profile.checkpoint } else { 0 });
        if resume {
            self.game
                .restore_score(self.profile.score, self.profile.kills);
        }
        self.save();
        self.launch();
    }
    fn retry(&mut self) {
        self.game.retry();
        self.launch();
    }
    fn title_sequence(&mut self, pressed: u32) -> bool {
        let pattern = [Up, Up, Down, Down, Left, Right, Left, Right, B, A];
        if pressed == 0 {
            return false;
        }
        if pressed == pattern[self.code_progress].bit() {
            self.code_progress += 1;
        } else {
            self.code_progress = if pressed == Up.bit() {
                if self.code_progress == 2 {
                    2
                } else {
                    1
                }
            } else {
                0
            };
        }
        if self.code_progress != pattern.len() {
            return false;
        }
        self.bonus = !self.bonus;
        self.cursor = 0;
        self.code_progress = 0;
        self.panel_time = 1.5;
        self.cue(if self.bonus { Cue::Revive } else { Cue::Select });
        true
    }
    fn finish_encounter(&mut self) {
        if self.game.phase == Phase::Dead && self.lives > 1 {
            self.lives -= 1;
            self.game.revive();
            self.motion.revive();
            self.cue(Cue::Revive);
            self.jump = false;
            self.snap = false;
        } else {
            self.show(Page::Result)
        }
    }
    fn events(&mut self) {
        for index in 0..self.game.events.len() {
            let event = self.game.events[index];
            self.motion.effect(event.kind, event.pos);
            use EventKind::*;
            let cue = match event.kind {
                Shot => {
                    if self.game.player.spread <= 0. {
                        Cue::Shot
                    } else {
                        match self.game.player.power {
                            Power::Spread => Cue::Spread,
                            Power::Rapid => Cue::Rapid,
                            Power::Laser => Cue::Laser,
                        }
                    }
                }
                Drop => Cue::Drop,
                Crash => Cue::Crash,
                Splash => Cue::Splash,
                Pulse => Cue::Pulse,
                Breach => Cue::Rise,
                Hit | BossHit => Cue::Hit,
                Kill => Cue::Blast,
                Hurt => Cue::Hurt,
                Pickup => Cue::Pickup,
                Jump => Cue::Jump,
                Warning => Cue::Warning,
                Wave => Cue::Dash,
                Rise => Cue::Rise,
                Death if self.lives > 1 => Cue::Blast,
                Death => Cue::Lost,
                Checkpoint => {
                    if self.page != Page::Demo {
                        self.save()
                    }
                    Cue::Confirm
                }
                Clear => {
                    if self.page == Page::Demo {
                        self.cue(Cue::Win);
                        continue;
                    }
                    let stage = self.game.stage;
                    self.profile.records[stage] = self.profile.records[stage].max(self.game.score);
                    self.profile.stage = (stage + 1) % 8;
                    self.profile.unlocked = self.profile.unlocked.max(self.profile.stage);
                    self.profile.checkpoint = 0;
                    self.profile.score = 0;
                    self.profile.kills = 0;
                    self.profile.store();
                    Cue::Win
                }
                _ => continue,
            };
            self.cue(cue);
            if self.profile.impact {
                match event.kind {
                    Hurt => self.pad.rumble(0.74, 0.52, 165),
                    Kill | Rise | Clear | Crash => self.pad.rumble(0.43, 0.72, 110),
                    BossHit => self.pad.rumble(0.14, 0.26, 52),
                    _ => {}
                }
            }
        }
    }
    pub fn frame(&mut self, elapsed: f32, focused: bool) {
        let raw = self.pad.read(unsafe { rl::GetTime() });
        self.update(raw, elapsed, focused);
        let track = match self.page {
            Page::Title | Page::Map | Page::Controls => 0,
            Page::Play | Page::Demo if self.game.leaving() => 10,
            Page::Result if self.game.phase == Phase::Clear => 10,
            _ if self.game.boss.is_some() => 9,
            _ => self.game.stage + 1,
        };
        if let Some(audio) = &mut self.audio {
            audio.update(
                track,
                self.page == Page::Pause || !focused,
                self.profile.sound,
            );
        }
    }
    fn update(&mut self, frame: Frame, elapsed: f32, focused: bool) {
        let pads = &frame.mapped;
        let [(across, along), (pan, tilt)] = pads.sticks;
        let mut keys = pads.bits();
        for button in [
            Up, Down, Left, Right, A, B, X, Y, L1, R1, L2, R2, Start, Select,
        ] {
            if frame.active(button) {
                keys |= button.bit()
            }
        }
        if self.page != Page::Play {
            if along.abs() > 0.6 {
                keys |= if along > 0. { Down.bit() } else { Up.bit() }
            }
            if across.abs() > 0.6 {
                keys |= if across > 0. { Right.bit() } else { Left.bit() }
            }
        }
        let pressed = keys & !self.previous;
        self.previous = keys;
        let tap = |button: gizlet_device_input::Button| pressed & button.bit() != 0;
        let axis = |positive, negative| i32::from(tap(positive)) - i32::from(tap(negative));
        let direction = axis(Down, Up);
        self.panel_time += elapsed;
        if self.page != Page::Pause {
            self.motion.tick(elapsed)
        }
        if !focused {
            if self.page == Page::Play {
                self.show(Page::Pause)
            }
            return;
        }
        if self.page == Page::Title && self.title_sequence(pressed) {
            return;
        }
        if self.page == Page::Demo {
            if tap(B) || tap(Start) || tap(X) || tap(Y) || self.game.result_ready() {
                self.show(Page::Map);
                return;
            }
            if self.motion.stopped <= 0. {
                self.remaining = (self.remaining + elapsed).min(0.1);
                while self.remaining >= DT {
                    self.remaining -= DT;
                    let exiting = self.game.leaving();
                    self.game.step(self.game.autopilot());
                    if !exiting && self.game.leaving() {
                        self.cue(Cue::Rescue)
                    }
                    self.events();
                }
            }
            return;
        }
        if self.page == Page::Play {
            if self.game.leaving() && (tap(A) || tap(Start)) {
                self.show(Page::Result);
                return;
            }
            if tap(Start) && !matches!(self.game.phase, Phase::Clear | Phase::Dead) {
                self.show(Page::Pause);
                self.cue(Cue::Select);
                return;
            }
            if tap(X) {
                self.auto_run = !self.auto_run;
                self.cue(Cue::Select)
            }
            let lateral =
                f32::from(frame.active(Right) as u8) - f32::from(frame.active(Left) as u8);
            let forward = f32::from(frame.active(Up) as u8) - f32::from(frame.active(Down) as u8);
            let turn = f32::from(frame.active(R2) as u8) - f32::from(frame.active(L1) as u8);
            self.jump |= tap(A);
            self.snap |= tap(Y);
            if self.motion.stopped > 0. && self.profile.impact {
                return;
            }
            self.remaining = (self.remaining + elapsed).min(0.1);
            while self.remaining >= DT {
                self.remaining -= DT;
                let walk = forward - along;
                let input = Input {
                    forward: if self.auto_run && walk.abs() < 0.1 {
                        1.
                    } else {
                        walk
                    },
                    strafe: across + lateral,
                    turn: pan + turn,
                    look: -tilt,
                    jump: std::mem::take(&mut self.jump),
                    duck: frame.active(B) || frame.active(L2),
                    fire: frame.active(R1),
                    snap: std::mem::take(&mut self.snap),
                };
                let exiting = self.game.leaving();
                self.game.step(input);
                if !exiting && self.game.leaving() {
                    self.cue(Cue::Rescue)
                }
                self.events();
                if self.game.result_ready() {
                    self.finish_encounter();
                    break;
                }
            }
            return;
        }
        if tap(Select) {
            self.profile.zh = !self.profile.zh;
            self.profile.store();
            self.cue(Cue::Select);
        }
        if matches!(self.page, Page::Title | Page::Pause) && direction != 0 {
            let count = if self.page == Page::Pause {
                6
            } else if cfg!(target_os = "emscripten") {
                3
            } else {
                4
            };
            self.cursor = (self.cursor as i32 + direction).rem_euclid(count) as usize;
            self.cue(Cue::Select);
        }
        let accept = tap(A) || tap(Start);
        if accept {
            self.cue(Cue::Confirm)
        }
        match self.page {
            Page::Title => {
                if accept {
                    match self.cursor {
                        0 => self.enter(self.profile.stage, true),
                        1 => {
                            self.choice = self.profile.stage;
                            self.show(Page::Map)
                        }
                        2 => {
                            self.return_to = Page::Title;
                            self.show(Page::Controls)
                        }
                        _ => self.running = false,
                    }
                }
            }
            Page::Map => {
                let step = axis(Right, Left) + direction;
                if step != 0 {
                    self.choice = (self.choice as i32 + step).rem_euclid(8) as usize;
                    self.cue(Cue::Select);
                }
                if tap(B) {
                    self.show(Page::Title)
                } else if tap(X) || tap(Y) {
                    let start = if tap(X) {
                        crate::game::CHECKPOINTS - 1
                    } else {
                        0
                    };
                    self.game = Game::new(self.choice, start);
                    self.lives = 1;
                    self.motion = Motion::default();
                    self.auto_run = false;
                    self.show(Page::Demo);
                    if tap(Y) && self.profile.sound {
                        if let Some(audio) = &mut self.audio {
                            audio.stage_start()
                        }
                    }
                } else if accept && self.choice <= self.profile.unlocked {
                    self.enter(self.choice, false)
                }
            }
            Page::Controls => {
                if accept || tap(B) {
                    self.show(self.return_to)
                }
            }
            Page::Pause => {
                if tap(B) || tap(Start) {
                    self.show(Page::Play)
                } else if tap(A) {
                    match self.cursor {
                        0 => self.show(Page::Play),
                        1 => self.retry(),
                        2 => {
                            self.return_to = Page::Pause;
                            self.show(Page::Controls)
                        }
                        3 => {
                            self.profile.sound = !self.profile.sound;
                            self.profile.store()
                        }
                        4 => {
                            self.profile.impact = !self.profile.impact;
                            self.profile.store()
                        }
                        _ => self.show(Page::Title),
                    }
                }
            }
            Page::Result => {
                if tap(B) {
                    self.show(Page::Title)
                } else if accept {
                    if self.game.phase == Phase::Dead {
                        self.retry()
                    } else if self.game.stage == 7 {
                        self.show(Page::Title)
                    } else {
                        self.enter(self.profile.stage, true)
                    }
                }
            }
            Page::Play | Page::Demo => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tap(key: gizlet_device_input::Button) -> Frame {
        let mut state = Frame::default();
        state.presses[key as usize] = true;
        state
    }
    #[test]
    fn extra_credits_require_an_exact_title_sequence() {
        let mut client = Client::new(true);
        for key in [Up, Down, Up, Left, Left, B] {
            client.update(tap(key), DT, true);
            client.update(Frame::default(), DT, true);
        }
        assert!(!client.bonus);
        for key in [Up, Up, Down, Down, Left, Right, Left, Right, B, A] {
            client.update(tap(key), DT, true);
            client.update(Frame::default(), DT, true);
        }
        assert!(client.bonus);
        assert_eq!(client.page, Page::Title);
        client.launch();
        assert_eq!(client.lives, 30);
    }
    #[test]
    fn fatalities_spend_one_credit_and_only_then_offer_continue() {
        let mut client = Client::new(true);
        client.launch();
        for expected in [2, 1, 0] {
            client.game.player.hp = 1;
            for _ in 0..60 * 30 {
                client.game.step(Input::default());
                if client.game.phase == Phase::Dead {
                    break;
                }
            }
            assert_eq!(client.game.phase, Phase::Dead);
            client.finish_encounter();
            if expected == 0 {
                break;
            }
            assert_eq!(client.lives, expected);
            assert_eq!(client.page, Page::Play);
            assert!(client.game.player.hp > 0);
        }
        assert_eq!(client.page, Page::Result);
        client.update(tap(A), DT, true);
        assert_eq!(client.page, Page::Play);
        assert_eq!(client.lives, 3);
    }
    #[test]
    fn boss_exhibition_protects_campaign() {
        let mut client = Client::new(true);
        client.profile.stage = 1;
        client.profile.unlocked = 2;
        client.profile.checkpoint = 3;
        client.profile.score = 4930;
        let progress = client.profile.clone();
        client.show(Page::Map);
        client.choice = 7;
        client.update(tap(A), DT, true);
        assert_eq!(client.page, Page::Map);
        client.update(tap(X), DT, true);
        assert_eq!(client.page, Page::Demo);
        for _ in 0..60 * 160 {
            client.update(Frame::default(), DT, true);
            if client.page != Page::Demo {
                break;
            }
        }
        assert_eq!(client.page, Page::Map);
        assert_eq!(client.game.phase, Phase::Clear);
        assert_eq!(client.profile, progress);
    }
    #[test]
    fn mission_demo_shows_the_collapsing_span_without_spending_lives_or_saving() {
        let mut client = Client::new(true);
        let initial = client.profile.clone();
        client.show(Page::Map);
        client.update(tap(Y), DT, true);
        assert_eq!(client.page, Page::Demo);
        assert_eq!(client.game.deck, 0);
        let mut explosions = 0;
        for _ in 0..1500 {
            client.update(Frame::default(), DT, true);
            if client
                .game
                .events
                .iter()
                .any(|event| event.kind == EventKind::Crash)
            {
                explosions += 1
            }
            if client.game.deck >= 2 {
                break;
            }
        }
        assert!(explosions >= 4);
        client.update(tap(B), DT, true);
        assert_eq!(client.page, Page::Map);
        assert_eq!(client.profile, initial);
    }
    #[test]
    fn extraction_delays_the_result_and_allows_skip() {
        let mut client = Client::new(true);
        client.game = Game::new(7, 4);
        client.show(Page::Play);
        client.game.phase = Phase::Clear;
        client.game.phase_time = 0.;
        for _ in 0..120 {
            client.update(Frame::default(), DT, true)
        }
        assert_eq!(client.page, Page::Play);
        assert!(client.game.leaving());
        client.update(tap(A), DT, true);
        assert_eq!(client.page, Page::Result);
        client.update(Frame::default(), DT, true);
        client.update(tap(A), DT, true);
        assert_eq!(client.page, Page::Title);
    }
    #[test]
    fn pause_preserves_encounter_and_unfocus_stops_play() {
        let mut client = Client::new(true);
        client.show(Page::Play);
        client.update(tap(R1), DT, true);
        assert!(client.game.player.muzzle > 0.);
        let time = client.game.time;
        client.update(tap(Start), DT, true);
        client.update(Frame::default(), DT, true);
        assert_eq!(client.game.time, time);
        client.update(tap(B), DT, true);
        assert_eq!(client.page, Page::Play);
        client.update(Frame::default(), DT, false);
        assert_eq!(client.page, Page::Pause);
    }
}
