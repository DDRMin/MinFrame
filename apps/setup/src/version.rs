//! Ordering for the release grammar enforced by scripts/package_windows.py.
use std::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Install,
    Update,
    Repair,
    Uninstall,
    Newer,
    Unknown,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    Dev,
    Alpha,
    Beta,
    Rc,
    Stable,
}

fn parse(text: &str) -> Option<([u64; 3], Stage, Option<u64>)> {
    fn number(part: &str) -> Option<u64> {
        if part.bytes().all(|b| b.is_ascii_digit()) && (part == "0" || !part.starts_with('0')) {
            part.parse().ok()
        } else {
            None
        }
    }
    let (core, stage, revision) = match text.split_once('-') {
        None => (text, Stage::Stable, None),
        Some((core, suffix)) => {
            let (name, revision) = match suffix.split_once('.') {
                Some((name, n)) => (name, Some(number(n)?)),
                None => (suffix, None),
            };
            let stage = match name {
                "dev" => Stage::Dev,
                "alpha" => Stage::Alpha,
                "beta" => Stage::Beta,
                "rc" => Stage::Rc,
                _ => return None,
            };
            (core, stage, revision)
        }
    };
    let mut parts = core.split('.');
    let values = [
        number(parts.next()?)?,
        number(parts.next()?)?,
        number(parts.next()?)?,
    ];
    parts.next().is_none().then_some((values, stage, revision))
}

pub fn action(installed: Option<&str>, candidate: &str, remove: bool) -> Action {
    if remove {
        return Action::Uninstall;
    }
    let Some(old) = installed else {
        return Action::Install;
    };
    let (Some(old), Some(new)) = (parse(old), parse(candidate)) else {
        return Action::Unknown;
    };
    match old.cmp(&new) {
        Ordering::Less => Action::Update,
        Ordering::Equal => Action::Repair,
        Ordering::Greater => Action::Newer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_and_prerelease_order() {
        let versions = [
            "0.0.9",
            "0.1.0-dev",
            "0.1.0-dev.1",
            "0.1.0-alpha",
            "0.1.0-beta",
            "0.1.0-rc.2",
            "0.1.0-rc.10",
            "0.1.0",
            "0.9.0",
            "0.10.0",
            "1.0.0-dev",
        ];
        for pair in versions.windows(2) {
            assert_eq!(action(Some(pair[0]), pair[1], false), Action::Update);
            assert_eq!(action(Some(pair[1]), pair[0], false), Action::Newer);
            assert_eq!(action(Some(pair[0]), pair[0], false), Action::Repair);
        }
    }

    #[test]
    fn damaged_registration_does_not_authorize_replacement() {
        for old in [
            "",
            "v1.2.0",
            "1.2",
            "0.2.1.4",
            "01.0.0",
            "1.0.0-rc.",
            "1.0.0-rc.+3",
            "2.0.0-unknown",
        ] {
            assert_eq!(action(Some(old), "1.0.0", false), Action::Unknown);
            assert_eq!(action(Some(old), "1.0.0", true), Action::Uninstall);
        }
        assert_eq!(action(None, "1.0.0", false), Action::Install);
    }
}
