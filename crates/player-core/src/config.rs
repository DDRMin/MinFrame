use serde::Deserialize;
use std::str::FromStr;

/// Launch configuration. Unknown keys are rejected to catch misspellings.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Selected playback budget.
    pub profile: Profile,
}

/// The user selects a fixed policy. No automatic switching yet.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    Performance,
    #[default]
    Balanced,
    BatterySaver,
}

impl FromStr for Profile {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "balanced" => Ok(Self::Balanced),
            "performance" => Ok(Self::Performance),
            "battery-saver" => Ok(Self::BatterySaver),
            _ => Err(format!("unknown profile {s:?}")),
        }
    }
}

/// Allowed scaling kernels.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Kernel {
    EwaLanczos,
    Spline36,
    Bicubic,
    Bilinear,
}

/// Budget for future UI motion, glass and thumbnail work.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Effects {
    Full,
    Balanced,
    Minimal,
}

/// Only reviewed settings can reach the engine.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub scale: Kernel,
    pub chroma: Kernel,
    pub effects: Effects,
    pub deband: bool,
}

impl Config {
    /// Resolve the selected, compile-time embedded TOML profile.
    pub fn settings(&self) -> Result<Settings, String> {
        let source = match self.profile {
            Profile::Performance => include_str!("../../../profiles/performance.toml"),
            Profile::Balanced => include_str!("../../../profiles/balanced.toml"),
            Profile::BatterySaver => include_str!("../../../profiles/battery-saver.toml"),
        };
        toml::from_str(source).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configuration() {
        assert_eq!(
            toml::from_str::<Config>("").unwrap().profile,
            Profile::Balanced
        );
        assert!(toml::from_str::<Config>("script='foo'").is_err());
        assert!(toml::from_str::<Config>("profile='fast'").is_err());
        assert!("other".parse::<Profile>().is_err());
    }
    #[test]
    fn budgets() {
        for (name, effect) in [
            ("balanced", Effects::Balanced),
            ("performance", Effects::Full),
            ("battery-saver", Effects::Minimal),
        ] {
            let config: Config = toml::from_str(&format!("profile='{name}'")).unwrap();
            assert_eq!(config.profile, name.parse().unwrap());
            let settings = config.settings().unwrap();
            assert_eq!(settings.effects, effect);
            assert!(!settings.deband);
        }
    }
}
