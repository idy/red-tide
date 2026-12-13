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
    fn start(path: &CStr) -> Option<Self> {
        unsafe {
            let mut music = rl::LoadMusicStream(path.as_ptr());
            if !rl::IsMusicValid(music) || music.stream.buffer.is_null() {
                rl::UnloadMusicStream(music);
                return None;
            }
            music.looping = true;
            rl::SetMusicVolume(music, 0.0);
            rl::PlayMusicStream(music);
            Some(Self { music, gain: 0.0 })
        }
    }

    fn update(&mut self, target: f32, delta: f32) {
        unsafe {
            if self.gain != target {
                self.gain += (target - self.gain).clamp(-delta, delta);
                rl::SetMusicVolume(self.music, self.gain);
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
            let wave = rl::LoadWave(path.as_ptr());
            if rl::IsWaveValid(wave) {
                for &pitch in pitches {
                    let sound = rl::LoadSoundFromWave(wave);
                    if rl::IsSoundValid(sound) {
                        if pitch != 1.0 {
                            rl::SetSoundPitch(sound, pitch);
                        }
                        voices.push(sound);
                    } else {
                        rl::UnloadSound(sound);
                    }
                }
            }
            rl::UnloadWave(wave);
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
}

impl Drop for Effect {
    fn drop(&mut self) {
        for &sound in &self.voices {
            unsafe { rl::UnloadSound(sound) }
        }
    }
}

pub struct Audio {
    track: Option<usize>,
    current: Option<Stream>,
    outgoing: Option<Stream>,
    effects: Vec<Effect>,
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
                Effect::load(c"assets/audio/hit.ogg", 0.29, 0.046, &[1.0, 1.08, 0.95]),
                Effect::load(c"assets/audio/blast.ogg", 0.54, 0.11, &[1.0, 0.91, 1.065]),
                Effect::load(c"assets/audio/hurt.ogg", 0.56, 0.18, &[1.0]),
                Effect::load(c"assets/audio/jump.ogg", 0.31, 0.12, &[1.0]),
                Effect::load(c"assets/audio/pickup.ogg", 0.49, 0.08, &[1.0, 1.12246]),
                Effect::load(c"assets/audio/warning.ogg", 0.37, 0.35, &[1.0]),
                Effect::load(c"assets/audio/rise.ogg", 0.54, 1.2, &[1.0]),
                Effect::load(c"assets/audio/win.ogg", 0.52, 0.9, &[1.0]),
                Effect::load(c"assets/audio/lost.ogg", 0.54, 0.9, &[1.0]),
                Effect::load(c"assets/audio/dash.ogg", 0.38, 0.09, &[1.0, 1.045]),
            ]
        } else {
            Vec::new()
        };
        Self {
            track: None,
            current: None,
            outgoing: None,
            effects,
            activity: 0.0,
            duck: 0.0,
            paused: false,
            enabled: true,
            device,
        }
    }

    pub fn update(&mut self, track: usize, paused: bool, enabled: bool) {
        if self.device.is_none() {
            return;
        }
        let elapsed = unsafe { rl::GetFrameTime() }.clamp(0.001, 0.1);
        let suspended = self.paused || !self.enabled;
        if (self.enabled && !enabled) || (!self.paused && paused) {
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
        if self.track != Some(track) {
            self.track = Some(track);
            self.outgoing = self.current.take().filter(|_| !suspended);
            self.current = TRACKS.get(track).and_then(|path| Stream::start(path));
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
            let level = if track == 0 || track == 10 {
                0.61
            } else {
                0.50
            };
            stream.update(level * (1.0 - 0.47 * (self.duck * 4.0).min(1.0)), delta);
        }
    }

    pub fn play(&mut self, cue: Cue) {
        if !self.enabled || (self.paused && !matches!(cue, Cue::Select | Cue::Confirm)) {
            return;
        }
        let duration: f32 = match cue {
            Cue::Warning | Cue::Hurt => 0.42,
            Cue::Rise => 0.85,
            Cue::Win | Cue::Lost => 1.15,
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
