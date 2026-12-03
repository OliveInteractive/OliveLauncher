use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::{PROJECT_DIRS, error::Error};

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Config {
    pub ui_mode: UiMode,
    pub security_checks: bool,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub enum UiMode {
    Light,
    #[default]
    Dark,
}

impl Config {
    pub fn get() -> Result<Self, Error> {
        let config_file_path = PROJECT_DIRS.config_dir().join("config.toml");
        let config: Self = if let Ok(config_string) = std::fs::read_to_string(&config_file_path)
            && let Ok(config_parsed) = toml::from_str(&config_string)
        {
            config_parsed
        } else {
            std::fs::write(
                config_file_path,
                toml::to_string(&Config::default()).unwrap(),
            )?;
            Config::default()
        };
        Ok(config)
    }

    pub fn write(&self) -> Result<(), Error> {
        let config_file_path = PROJECT_DIRS.config_dir().join("config.toml");
        std::fs::write(config_file_path, toml::to_string(&self).unwrap())?;
        Ok(())
    }
}

pub fn get_project_dirs() -> ProjectDirs {
    directories::ProjectDirs::from("org", "oliveinteractive", "olive")
        .expect("failed to get project directories")
}
