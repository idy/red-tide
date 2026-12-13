use raylib_sys as rl;
use std::ffi::CStr;
use std::sync::atomic::{AtomicBool, Ordering};

const TRACKS: [&CStr; 11] = [
    c"assets/audio/title.ogg",
    c"assets/audio/train.ogg",
    c"assets/audio/city.ogg",
    c"assets/audio/elevator.ogg",
    c"assets/audio/mine.ogg",
    c"assets/audio/lab.ogg",
    c"assets/audio/foundry.ogg",
    c"assets/audio/fleet.ogg",
    c"assets/audio/mind.ogg",
    c"assets/audio/boss.ogg",
    c"assets/audio/victory.ogg",
];

const STAGE_TRANSPOSE: [i8; 9] = [0, 5, -5, 5, -4, -6, 1, -2, -5];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Confirm,
    Select,
    Shot,
    Hit,
    Blast,
    Hurt,
    Jump,
    Pickup,
    Warning,
    Rise,
    Win,
    Lost,
    Dash,
    Drop,
    Revive,
    Rapid,
    Laser,
    Spread,
    Crash,
    Splash,
    Pulse,
    Rescue,
}

static DEVICE_IN_USE: AtomicBool = AtomicBool::new(false);

struct Device;

impl Device {
    fn open() -> Option<Self> {
        if DEVICE_IN_USE.swap(true, Ordering::AcqRel) {
            return None;
        }
        unsafe {
            if !rl::IsAudioDeviceReady() {
                rl::InitAudioDevice();
                if rl::IsAudioDeviceReady() {
                    return Some(Self);
                }
            }
        }
        DEVICE_IN_USE.store(false, Ordering::Release);
        None
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe { rl::CloseAudioDevice() }
        DEVICE_IN_USE.store(false, Ordering::Release);
    }
}

struct Stream {
    music: rl::Music,
    gain: f32,
}

impl Stream {
    fn load(path: &CStr) -> Option<Self> {
        unsafe {
            let mut music = rl::LoadMusicStream(path.as_ptr());
            if !rl::IsMusicValid(music) || music.stream.buffer.is_null() {
                rl::UnloadMusicStream(music);
                return None;
            }
            music.looping = true;
            Some(Self { music, gain: 0.0 })
        }
    }

    fn update(&mut self, target: f32, delta: f32) {
        unsafe {
            if self.gain != target {
                let starting = self.gain == 0.0;
                self.gain += (target - self.gain).clamp(-delta, delta);
                rl::SetMusicVolume(self.music, self.gain);
                if starting {
                    rl::PlayMusicStream(self.music);
                }
            }
            rl::UpdateMusicStream(self.music);
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe { rl::UnloadMusicStream(self.music) }
    }
}

#[derive(Default)]
struct Effect {
    voices: Vec<rl::Sound>,
    next: usize,
    gain: f32,
    spacing: f32,
    cooldown: f32,
}

impl Effect {
    fn load(path: &CStr, gain: f32, spacing: f32, pitches: &[f32]) -> Self {
        let mut voices = Vec::with_capacity(pitches.len());
        unsafe {
            for &pitch in pitches {
                let sound = if let Some(&source) = voices.first() {
                    let alias = rl::LoadSoundAlias(source);
                    if !rl::IsSoundValid(alias) {
                        rl::UnloadSoundAlias(alias);
                        break;
                    }
                    alias
                } else {
                    let source = rl::LoadSound(path.as_ptr());
                    if !rl::IsSoundValid(source) {
                        rl::UnloadSound(source);
                        return Self::default();
                    }
                    source
                };
                if pitch != 1.0 {
                    rl::SetSoundPitch(sound, pitch);
                }
                voices.push(sound);
            }
        }
        Self {
            voices,
            next: 0,
            gain,
            spacing,
            cooldown: 0.0,
        }
    }

    fn play(&mut self, headroom: f32) -> bool {
        if self.cooldown > 0.0 || self.voices.is_empty() {
            return false;
        }
        let voice = self.voices[self.next];
        unsafe {
            rl::SetSoundVolume(voice, self.gain * headroom);
            rl::PlaySound(voice);
        }
        self.next = (self.next + 1) % self.voices.len();
        self.cooldown = self.spacing;
        true
    }

    fn stop(&mut self) {
        for &sound in &self.voices {
            unsafe { rl::StopSound(sound) }
        }
        self.cooldown = 0.0;
    }

    fn playing(&self) -> bool {
        self.voices
            .iter()
            .any(|sound| unsafe { rl::IsSoundPlaying(*sound) })
    }
}

impl Drop for Effect {
    fn drop(&mut self) {
        if let Some((&source, aliases)) = self.voices.split_first() {
            for &alias in aliases {
                unsafe { rl::UnloadSoundAlias(alias) }
            }
            unsafe { rl::UnloadSound(source) }
        }
    }
}

pub struct Audio {
    track: Option<usize>,
    current: Option<Stream>,
    outgoing: Option<Stream>,
    effects: Vec<Effect>,
    fanfare: Effect,
    stage_pending: bool,
    activity: f32,
    duck: f32,
    paused: bool,
    enabled: bool,
    device: Option<Device>,
}

impl Default for Audio {
    fn default() -> Self {
        Self::new()
    }
}

impl Audio {
    pub fn new() -> Self {
        let device = Device::open();
        let effects = if device.is_some() {
            vec![
                Effect::load(c"assets/audio/confirm.ogg", 0.46, 0.07, &[1.0]),
                Effect::load(c"assets/audio/select.ogg", 0.35, 0.04, &[1.0]),
                Effect::load(c"assets/audio/shot.ogg", 0.34, 0.046, &[1.0, 0.96, 1.035]),
                Effect::load(c"assets/audio/hit.ogg", 0.32, 0.046, &[1.0, 1.08, 0.95]),
                Effect::load(c"assets/audio/blast.ogg", 0.54, 0.11, &[1.0, 0.91, 1.065]),
                Effect::load(c"assets/audio/hurt.ogg", 0.56, 0.18, &[1.0]),
                Effect::load(c"assets/audio/jump.ogg", 0.31, 0.12, &[1.0]),
                Effect::load(c"assets/audio/pickup.ogg", 0.44, 0.18, &[1.0, 1.12246]),
                Effect::load(c"assets/audio/warning.ogg", 0.37, 0.35, &[1.0]),
                Effect::load(c"assets/audio/rise.ogg", 0.54, 1.2, &[1.0]),
                Effect::load(c"assets/audio/win.ogg", 0.52, 0.9, &[1.0]),
                Effect::load(c"assets/audio/lost.ogg", 0.54, 0.9, &[1.0]),
                Effect::load(c"assets/audio/dash.ogg", 0.38, 0.09, &[1.0, 1.045]),
                Effect::load(c"assets/audio/drop.ogg", 0.34, 0.2, &[1.0]),
                Effect::load(c"assets/audio/revive.ogg", 0.48, 0.42, &[1.0]),
                Effect::load(c"assets/audio/rapid.ogg", 0.28, 0.04, &[1.0, 1.062, 0.965]),
                Effect::load(c"assets/audio/laser.ogg", 0.33, 0.065, &[1.0, 1.035]),
                Effect::load(c"assets/audio/spread.ogg", 0.36, 0.065, &[1.0, 0.96, 1.04]),
                Effect::load(c"assets/audio/crash.ogg", 0.48, 0.09, &[1.0, 0.885, 1.09]),
                Effect::load(c"assets/audio/splash.ogg", 0.48, 0.22, &[1.0, 0.92]),
                Effect::load(c"assets/audio/pulse.ogg", 0.46, 0.24, &[1.0]),
                Effect::load(c"assets/audio/rescue.ogg", 0.55, 3.2, &[1.0]),
            ]
        } else {
            Vec::new()
        };
        let fanfare = if device.is_some() {
            Effect::load(c"assets/audio/stage_start.ogg", 0.56, 0.0, &[1.0])
        } else {
            Effect::default()
        };
        Self {
            track: None,
            current: None,
            outgoing: None,
            effects,
            fanfare,
            stage_pending: false,
            activity: 0.0,
            duck: 0.0,
            paused: false,
            enabled: true,
            device,
        }
    }

    pub fn stage_start(&mut self) {
        self.stage_pending = self.enabled && self.device.is_some();
    }

    pub fn update(&mut self, track: usize, paused: bool, enabled: bool) {
        if self.device.is_none() {
            return;
        }
        let elapsed = unsafe { rl::GetFrameTime() }.clamp(0.001, 0.1);
        let suspended = self.paused || !self.enabled;
        let entering = std::mem::take(&mut self.stage_pending);
        if (self.enabled && !enabled) || (!self.paused && paused) {
            self.fanfare.stop();
            for effect in &mut self.effects {
                effect.stop();
            }
            self.activity = 0.0;
            self.duck = 0.0;
            self.outgoing = None;
            if let Some(stream) = &self.current {
                unsafe { rl::PauseMusicStream(stream.music) }
            }
        }
        self.paused = paused;
        self.enabled = enabled;
        self.activity *= 1.0 - elapsed * 5.0;
        for effect in &mut self.effects {
            effect.cooldown = (effect.cooldown - elapsed).max(0.0);
        }
        if paused || !enabled {
            return;
        }
        if self.track != Some(track) || entering {
            self.fanfare.stop();
            if self.track == Some(10) {
                self.effects[Cue::Rescue as usize].stop();
                self.duck = 0.0;
            }
            self.track = Some(track);
            self.outgoing = self
                .current
                .take()
                .filter(|stream| !suspended && stream.gain > 0.0);
            self.current = TRACKS.get(track).and_then(|path| Stream::load(path));
            if entering && (1..=STAGE_TRANSPOSE.len()).contains(&track) {
                if let Some(&sound) = self.fanfare.voices.first() {
                    self.effects[Cue::Confirm as usize].stop();
                    let semitones = f32::from(STAGE_TRANSPOSE[track - 1]);
                    unsafe { rl::SetSoundPitch(sound, 2.0_f32.powf(semitones / 12.0)) }
                    self.fanfare.play(1.0);
                }
            }
        } else if suspended {
            if let Some(stream) = &self.current {
                unsafe { rl::ResumeMusicStream(stream.music) }
            }
        }
        let delta = elapsed * 3.8;
        if let Some(stream) = &mut self.outgoing {
            stream.update(0.0, delta);
            if stream.gain == 0.0 {
                self.outgoing = None;
            }
        }
        self.duck = (self.duck - elapsed).max(0.0);
        if let Some(stream) = &mut self.current {
            let downbeat = stream.gain == 0.0 && self.outgoing.is_none();
            if stream.gain == 0.0 && self.fanfare.playing() {
                return;
            }
            let level = if track == 0 || track == 10 {
                0.61
            } else {
                0.50
            };
            let target = level * (1.0 - 0.47 * (self.duck * 4.0).min(1.0));
            stream.update(target, if downbeat { target } else { delta });
        }
    }

    pub fn play(&mut self, cue: Cue) {
        if !self.enabled || (self.paused && !matches!(cue, Cue::Select | Cue::Confirm)) {
            return;
        }
        let duration: f32 = match cue {
            Cue::Warning | Cue::Hurt => 0.42,
            Cue::Pickup => 0.29,
            Cue::Pulse => 0.36,
            Cue::Revive => 0.58,
            Cue::Rise => 0.85,
            Cue::Win | Cue::Lost => 1.15,
            Cue::Rescue => 1.85,
            _ => 0.0,
        };
        let floor = if duration > 0.0 { 0.79 } else { 0.54 };
        let headroom = (1.0 - (self.activity - 2.0).max(0.0) * 0.055).max(floor);
        if self
            .effects
            .get_mut(cue as usize)
            .is_some_and(|effect| effect.play(headroom))
        {
            self.activity += 1.0;
            self.duck = self.duck.max(duration);
        }
    }
}
