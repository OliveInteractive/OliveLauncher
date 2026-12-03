use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Error: {0}")]
    Generic(String),

    #[error(transparent)]
    IO(#[from] std::io::Error),

    #[error(transparent)]
    KEYRING(#[from] keyring::Error),

    #[error(transparent)]
    MICROSOFTAUTH(#[from] lighty_launcher::auth::AuthError),

    #[error(transparent)]
    INSTALL(#[from] lighty_launcher::launch::InstallerError),

    #[error(transparent)]
    REQWEST(#[from] reqwest::Error),

    #[error(transparent)]
    TOMLDE(#[from] toml::de::Error),

    #[error(transparent)]
    TOMLSER(#[from] toml::ser::Error),

    #[error(transparent)]
    SERDEJSON(#[from] serde_json::Error),

    #[error(transparent)]
    IMAGE(#[from] image::ImageError),
}
