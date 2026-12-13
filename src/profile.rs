use crate::game::CHECKPOINTS;
#[cfg(not(target_os = "emscripten"))]
use std::{env, fs, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub zh: bool,
    pub sound: bool,
    pub impact: bool,
    pub unlocked: usize,
    pub stage: usize,
    pub checkpoint: usize,
    pub score: u32,
    pub kills: u32,
    pub records: [u32; 8],
}
impl Default for Profile {
    fn default() -> Self {
        #[cfg(target_os = "emscripten")]
        let zh = unsafe { red_tide_chinese() != 0 };
        #[cfg(not(target_os = "emscripten"))]
        let zh = env::var("GIZLET_LANG")
            .or_else(|_| env::var("LANG"))
            .unwrap_or_default()
            .starts_with("zh");
        Self {
            zh,
            sound: true,
            impact: true,
            unlocked: 0,
            stage: 0,
            checkpoint: 0,
            score: 0,
            kills: 0,
            records: [0; 8],
        }
    }
}

impl Profile {
    pub fn read() -> Self {
        restore()
            .as_deref()
            .and_then(Self::decode)
            .unwrap_or_default()
    }
    fn encode(&self) -> String {
        let mut data = format!(
            "RT1 {} {} {} {} {} {} {} {}",
            self.zh as u8,
            self.sound as u8,
            self.impact as u8,
            self.unlocked,
            self.stage,
            self.checkpoint,
            self.score,
            self.kills
        );
        for record in self.records {
            data.push_str(&format!(" {record}"))
        }
        data
    }
    fn decode(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        if words.next()? != "RT1" {
            return None;
        }
        let mut number = || words.next()?.parse::<u32>().ok();
        let mut record = Self {
            zh: number()? != 0,
            sound: number()? != 0,
            impact: number()? != 0,
            unlocked: number()? as usize,
            stage: number()? as usize,
            checkpoint: number()? as usize,
            score: number()?,
            kills: number()?,
            records: [0; 8],
        };
        for high in &mut record.records {
            *high = number()?
        }
        (record.stage <= record.unlocked && record.unlocked < 8 && record.checkpoint < CHECKPOINTS)
            .then_some(record)
    }
    pub fn store(&self) {
        persist(&self.encode())
    }
}

#[cfg(not(target_os = "emscripten"))]
fn folder() -> Option<PathBuf> {
    env::var_os("GIZLET_SAVE_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .map(|base| PathBuf::from(base).join(".local/share/io.gizlet.idy.red-tide"))
        })
}
#[cfg(not(target_os = "emscripten"))]
fn restore() -> Option<String> {
    fs::read_to_string(folder()?.join("flight-v1")).ok()
}
#[cfg(not(target_os = "emscripten"))]
fn persist(data: &str) {
    let Some(base) = folder() else { return };
    let temp = base.join("flight-v1.tmp");
    if let Err(error) = fs::create_dir_all(&base)
        .and_then(|_| fs::write(&temp, data))
        .and_then(|_| fs::rename(temp, base.join("flight-v1")))
    {
        eprintln!("Red Tide save: {error}");
    }
}
#[cfg(target_os = "emscripten")]
unsafe extern "C" {
    fn red_tide_chinese() -> i32;
    fn red_tide_load(buffer: *mut u8, length: usize) -> usize;
    fn red_tide_save(text: *const std::ffi::c_char);
}
#[cfg(target_os = "emscripten")]
fn restore() -> Option<String> {
    let mut bytes = [0; 512];
    let length = unsafe { red_tide_load(bytes.as_mut_ptr(), bytes.len()) };
    String::from_utf8(bytes[..length].to_vec()).ok()
}
#[cfg(target_os = "emscripten")]
fn persist(data: &str) {
    let value = std::ffi::CString::new(data).unwrap();
    unsafe { red_tide_save(value.as_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_progress_and_settings() {
        let profile = Profile {
            stage: 6,
            unlocked: 7,
            checkpoint: 3,
            records: [34500; 8],
            impact: false,
            ..Default::default()
        };
        assert_eq!(Profile::decode(&profile.encode()), Some(profile));
    }
    #[test]
    fn rejects_incomplete_and_out_of_range_saves() {
        assert!(Profile::decode("RT1 0").is_none());
        let invalid = Profile {
            checkpoint: CHECKPOINTS,
            ..Default::default()
        };
        assert!(Profile::decode(&invalid.encode()).is_none());
    }
}
