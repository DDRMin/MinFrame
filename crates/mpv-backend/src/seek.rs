//! One async command at a time. The pinned mpv seek command replies after
//! queueing work. SEEK and PLAYBACK_RESTART follow when that work runs.
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) enum Seek {
    #[default]
    Idle,
    // Relative and keyframe requests have no known absolute destination.
    Submitted(Option<f64>),
    Queued(f64),
    Accepted(f64),
    Started(f64),
}

impl Seek {
    pub fn busy(self) -> bool {
        matches!(self, Self::Submitted(_) | Self::Queued(_))
    }

    pub fn target(self) -> Option<f64> {
        match self {
            Self::Idle => None,
            Self::Submitted(target) => target,
            Self::Queued(t) | Self::Accepted(t) | Self::Started(t) => Some(t),
        }
    }

    /// Return the newest deferred request for submission, even on failure.
    pub fn reply(&mut self, success: bool) -> Option<f64> {
        match *self {
            Self::Queued(t) => {
                *self = Self::Idle;
                return Some(t);
            }
            Self::Submitted(Some(t)) if success => *self = Self::Accepted(t),
            Self::Submitted(_) => *self = Self::Idle,
            _ => (),
        }
        None
    }

    pub fn started(&mut self) {
        if let Self::Accepted(t) = *self {
            *self = Self::Started(t);
        }
    }

    pub fn restarted(&mut self) {
        // A restart for the previous seek can arrive even after the new
        // command reply. Wait for the new seek to actually start.
        if matches!(self, Self::Started(_)) {
            *self = Self::Idle;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Seek;

    #[test]
    fn stale_restarts_do_not_release_a_new_target() {
        let mut seek = Seek::Submitted(Some(72.));
        seek.started();
        seek.restarted();
        assert_eq!(seek.target(), Some(72.));
        assert_eq!(seek.reply(true), None);
        assert!(!seek.busy());
        seek.restarted();
        assert_eq!(seek.target(), Some(72.));
        seek.started();
        seek.restarted();
        assert_eq!(seek.target(), None);
    }

    #[test]
    fn queued_target_survives_an_earlier_failure() {
        let mut seek = Seek::Queued(12.);
        assert!(seek.busy());
        assert_eq!(seek.target(), Some(12.));
        assert_eq!(seek.reply(false), Some(12.));
        assert_eq!(seek, Seek::Idle);
        seek = Seek::Submitted(Some(12.));
        assert_eq!(seek.reply(false), None);
        assert_eq!(seek, Seek::Idle);
    }
}
