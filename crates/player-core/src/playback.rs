use std::path::Path;

/// An existing regular file, resolved before passing it as a literal argument.
#[derive(Debug)]
pub struct Media(String);
impl Media {
    /// Reject URLs, devices, network shares and non-Unicode paths.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        #[cfg(windows)]
        if path
            .to_string_lossy()
            .replace('/', "\\")
            .starts_with("\\\\")
        {
            return Err("expected a local drive path".into());
        }
        let full = path
            .canonicalize()
            .map_err(|e| format!("cannot open {path:?}: {e}"))?;
        let name = full.to_str().ok_or("path must be valid Unicode")?;
        #[cfg(windows)]
        let name = {
            let s = name.strip_prefix(r"\\?\").unwrap_or(name);
            if s.as_bytes().get(1..3) != Some(b":\\") || s[3..].contains(':') {
                return Err("expected a local drive file".into());
            }
            s
        };
        if !full.is_file() {
            return Err("expected a regular file".into());
        }
        Ok(Self(name.to_owned()))
    }
    /// Absolute UTF-8 filename for the playback backend.
    pub fn path(&self) -> &str {
        &self.0
    }
}

/// Transport requests. Seek is relative in seconds, volume is a percentage.
#[derive(Debug, Clone, Copy)]
pub enum Command {
    Pause(bool),
    Seek(i32),
    Volume(u8),
    /// Speed in percent from 0.25× to 4×.
    Speed(u16),
}
impl Command {
    /// Keep user volume below amplification and reject nonsensical seeks.
    pub fn validate(self) -> Result<Self, String> {
        match self {
            Self::Volume(101..) => Err("volume outside 0..100".into()),
            Self::Seek(0) => Err("empty seek".into()),
            Self::Speed(0..25 | 401..) => Err("speed outside 0.25x..4x".into()),
            _ => Ok(self),
        }
    }
}

/// Events copied out of the backend's transient event storage.
#[derive(Debug, PartialEq)]
pub enum Event {
    Loaded,
    Restart,
    /// Refresh the timeline even if playback is paused and no restart follows.
    SeekFailed,
    VideoChanged,
    End,
    Shutdown,
}

/// Called by one owner on wakeup until the event queue is empty.
pub trait Playback {
    fn open(&mut self, media: &Media) -> Result<(), String>;
    fn send(&mut self, command: Command) -> Result<(), String>;
    fn next_event(&mut self) -> Result<Option<Event>, String>;
}

/// State of a single-file playback session.
#[derive(Debug, Default, PartialEq)]
pub enum State {
    #[default]
    Loading,
    Playing,
    Paused,
    Ended,
}
impl State {
    /// Track confirmed transport changes, keeping terminal states sticky.
    pub fn update(&mut self, event: &Event) {
        match (&self, event) {
            (Self::Ended, _) => (),
            (_, Event::End | Event::Shutdown) => *self = Self::Ended,
            (Self::Loading, Event::Loaded) => *self = Self::Playing,
            _ => (),
        }
    }
    /// Reflect pause only after the backend accepted it.
    pub fn paused(&mut self, value: bool) {
        if matches!(self, Self::Playing | Self::Paused) {
            *self = if value { Self::Paused } else { Self::Playing };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transitions() {
        let mut state = State::default();
        state.update(&Event::Loaded);
        state.paused(true);
        state.update(&Event::Restart);
        assert_eq!(state, State::Paused);
        state.paused(false);
        assert_eq!(state, State::Playing);
        state.update(&Event::End);
        state.update(&Event::Loaded);
        assert_eq!(state, State::Ended);
    }
    #[test]
    fn invalid_commands() {
        assert!(Command::Speed(0).validate().is_err());
        assert!(Command::Speed(17).validate().is_err());
        assert!(Command::Speed(100).validate().is_ok());
        assert!(Command::Seek(0).validate().is_err());
        assert!(Command::Seek(-5).validate().is_ok());
        assert!(Command::Volume(101).validate().is_err());
    }
    #[test]
    fn local_files() {
        assert!(Media::open(".").is_err());
        assert!(Media::open("https://example.invalid/movie").is_err());
        assert!(Media::open("Cargo.toml").is_ok());
    }
}
