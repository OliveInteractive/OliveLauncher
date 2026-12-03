use base64::Engine;
use iced_mc_skin::ArmVariant;
use iced_mc_skin::Skin;
use lighty_launcher::JavaDistribution;
use lighty_launcher::Launch;
use lighty_launcher::Loader;
use lighty_launcher::UserProfile;
use lighty_launcher::VersionBuilder;
use lighty_launcher::event::EventBus;
use lighty_launcher::launch::InstanceControl;
use lighty_launcher::launch::keys::KEY_GAME_DIRECTORY;
use lighty_launcher::mods::ModRequest;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Digest;
use std::io::ErrorKind;
use std::path::PathBuf;
use url::Url;

use crate::PROJECT_DIRS;
use crate::error::Error;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Instance {
    pub name: String,
    pub loader: ModLoader,
    pub loader_version: String,
    pub minecraft_version: String,
    pub game_dirs: PathBuf,
    pub java_dirs: PathBuf,
    pub runtime_dir: PathBuf,
    pub mods: Vec<Mod>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ModLoader {
    Fabric,
    NeoForge,
    Optifine,
    Quilt,
    Vanilla,
    Forge,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Mod {
    pub provider: ModProvider,
    pub enabled: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum ModProvider {
    Hosted {
        file_name: String,
        sha256: Option<String>,
        source_url: Option<Url>,
    },
    Curseforge {
        id: u32,
        file_id: Option<u32>,
    },
    Modrinth {
        identifier: String,
        version: Option<String>,
    },
}

impl Default for Instance {
    fn default() -> Self {
        let game_dirs = PROJECT_DIRS.data_dir().join("instances/default");
        Instance {
            name: "default".to_string(),
            loader: ModLoader::Fabric,
            loader_version: "0.20.1".to_string(),
            minecraft_version: "1.21.11".to_string(),
            game_dirs: game_dirs.clone(),
            java_dirs: PROJECT_DIRS.config_dir().join("jre"),
            runtime_dir: game_dirs,
            mods: vec![Mod {
                enabled: true,
                provider: ModProvider::Hosted {
                    file_name: "olive-latest.jar".to_string(),
                    sha256: None,
                    source_url: Some(Url::parse("https://github.com/OliveInteractive/OliveAssets/releases/latest/download/olive-1-21-11.jar").unwrap()),
                },
            }, Mod {
                enabled: true,
                provider: ModProvider::Modrinth { identifier: "fabric-api".to_string(), version: None }
            }, Mod {
                enabled: true,
                provider: ModProvider::Modrinth { identifier: "fabric-language-kotlin".to_string(), version: None }
            }],
        }
    }
}

impl Instance {
    pub fn quit(&self) {
        let version_builder = self.clone().to_version_builder();
        tokio::spawn(async move {
            for pid in version_builder.get_pids() {
                version_builder.close_instance(pid).await.unwrap()
            }
        });
    }

    pub fn to_version_builder(self) -> VersionBuilder<Loader> {
        let loader = match self.loader {
            ModLoader::Fabric => Loader::Fabric,
            ModLoader::NeoForge => Loader::NeoForge,
            ModLoader::Optifine => Loader::Optifine,
            ModLoader::Quilt => Loader::Quilt,
            ModLoader::Vanilla => Loader::Vanilla,
            ModLoader::Forge => Loader::Forge,
        };
        let mod_requests = self
            .mods
            .into_iter()
            .map(|instance_mod| match instance_mod.provider {
                ModProvider::Curseforge { id, file_id } => Some(ModRequest::CurseForge {
                    mod_id: id,
                    file_id,
                }),
                ModProvider::Modrinth {
                    identifier,
                    version,
                } => Some(ModRequest::Modrinth {
                    id_or_slug: identifier,
                    version,
                }),

                ModProvider::Hosted {
                    file_name: _,
                    sha256: _,
                    source_url: _,
                } => None,
            })
            .flatten()
            .collect();
        VersionBuilder {
            name: self.name,
            loader,
            loader_version: self.loader_version,
            minecraft_version: self.minecraft_version,
            game_dirs: self.game_dirs,
            java_dirs: self.java_dirs,
            runtime_dir: self.runtime_dir,
            mod_requests,
            modpack: None,
            ttl_override: None,
        }
    }
    pub async fn store(&self) -> Result<(), Error> {
        let instance_dir = PROJECT_DIRS.data_dir().join("instances").join(&self.name);
        tokio::fs::create_dir_all(&instance_dir).await?;
        tokio::fs::write(
            instance_dir.join("instance.toml"),
            toml::to_string(&self).unwrap(),
        )
        .await?;
        Ok(())
    }
}

pub async fn launch_minecraft(
    mut instance: Instance,
    profile: UserProfile,
    event_bus: EventBus,
    security_checks: bool,
) -> Result<(), Error> {
    let instance_dir = PROJECT_DIRS
        .data_dir()
        .join(format!("instances/{}", instance.name));
    let mods_dir = instance_dir.join("mods");
    let mut online_mods = instance
        .mods
        .clone()
        .into_iter()
        .map(|instance_mod| match instance_mod.provider {
            ModProvider::Curseforge { file_id: _, id: _ } => {
                error!("api key needed");
                None
            }
            ModProvider::Modrinth {
                identifier,
                version,
            } => Some(ModRequest::Modrinth {
                id_or_slug: identifier,
                version,
            }),
            _ => None,
        })
        .flatten()
        .collect();
    tokio::fs::create_dir_all(&mods_dir).await.unwrap();
    if security_checks {
        validate_mod_hashes(&mut instance, &mods_dir).await.unwrap()
    } else {
        download_mods(&mut instance, &mods_dir).await.unwrap()
    }
    let mut instance_version_builder = instance.to_version_builder();
    instance_version_builder
        .mod_requests
        .append(&mut online_mods);
    instance_version_builder
        .launch(&profile, JavaDistribution::Temurin)
        .with_event_bus(&event_bus)
        .with_arguments()
        .set(
            KEY_GAME_DIRECTORY,
            instance_dir.clone().into_string().unwrap(),
        )
        .done()
        .run()
        .await?;
    Ok(())
}

pub async fn get_skin(user_profile: UserProfile) -> Result<(Skin, ArmVariant), Error> {
    let profile = reqwest::get(format!(
        "https://api.mojang.com/users/profiles/minecraft/{}",
        user_profile.username
    ))
    .await?
    .bytes()
    .await?;
    let profile_json: Value = serde_json::from_slice(&profile).unwrap();
    let profile_id = if let Some(profile_id) = profile_json["id"].as_str() {
        profile_id
    } else {
        return Err(Error::Generic("user does not exist".to_string()));
    };
    let profile_res = reqwest::get(format!(
        "https://sessionserver.mojang.com/session/minecraft/profile/{}",
        profile_id
    ))
    .await?;
    let profile_json = profile_res.text().await?;
    let profile: Value = serde_json::from_str(&profile_json)?;
    let profile_properties = profile["properties"].as_array().unwrap()[0]["value"].clone();
    let skin_json: Value = serde_json::from_slice(
        &base64::prelude::BASE64_STANDARD
            .decode(profile_properties.as_str().unwrap())
            .unwrap(),
    )
    .unwrap();
    let skin = if let Some(textures) = skin_json["textures"].as_object()
        && let Some(skin) = textures["SKIN"].as_object()
    {
        skin
    } else {
        return Err(Error::Generic("account does not have a skin".into()));
    };
    let skin_url = if let Some(skin_url) = skin["url"].as_str() {
        skin_url
    } else {
        return Err(Error::Generic("skin url is missing".to_string()));
    };
    let skin_model = if let Some(skin_metadata) = skin.get("metadata")
        && let Some(skin_model_string) = skin_metadata["model"].as_str()
    {
        match skin_model_string {
            "classic" => ArmVariant::Classic,
            "slim" => ArmVariant::Slim,
            _ => ArmVariant::Classic,
        }
    } else {
        ArmVariant::Classic
    };
    let skin = reqwest::get(skin_url).await.unwrap();
    let skin = image::load_from_memory(&skin.bytes().await.unwrap().to_vec())?
        .to_rgba8()
        .into_raw();
    Ok((Skin::create(skin), skin_model))
}

async fn download_mods(instance: &mut Instance, mods_dir: &PathBuf) -> Result<(), Error> {
    let mods = instance
        .mods
        .iter_mut()
        .filter(|instance_mod| {
            if let ModProvider::Hosted {
                file_name: _,
                sha256: _,
                source_url: _,
            } = &instance_mod.provider
            {
                true
            } else {
                false
            }
        })
        .collect::<Vec<&mut Mod>>();
    for instance_mod in mods {
        if let ModProvider::Hosted {
            file_name,
            sha256,
            source_url,
        } = &mut instance_mod.provider
        {
            let mod_path = mods_dir.join(file_name);
            if !tokio::fs::try_exists(&mod_path).await?
                && let Some(source_url) = source_url
            {
                let mod_bytes = match reqwest::get(source_url.as_str()).await {
                    Ok(res) => res.bytes().await?,
                    Err(err) => {
                        error!("failed to fetch mod, skipping: {err}");
                        continue;
                    }
                };
                tokio::fs::write(&mod_path, &mod_bytes).await?;
                *sha256 = Some(hex::encode(sha2::Sha256::digest(mod_bytes)));
            }
        }
    }
    Ok(())
}

async fn validate_mod_hashes(instance: &mut Instance, mods_dir: &PathBuf) -> Result<(), Error> {
    let mods = instance
        .mods
        .iter_mut()
        .filter(|instance_mod| {
            if let ModProvider::Hosted {
                file_name: _,
                sha256: _,
                source_url: _,
            } = &instance_mod.provider
            {
                true
            } else {
                false
            }
        })
        .collect::<Vec<&mut Mod>>();
    for instance_mod in mods {
        if let ModProvider::Hosted {
            file_name,
            sha256,
            source_url,
        } = &mut instance_mod.provider
        {
            let mod_path = mods_dir.join(file_name);
            let local_mod_bytes = match tokio::fs::read(&mod_path).await /* read the mod file */ {
                Ok(mod_bytes) => mod_bytes,
                Err(err) => {
                    if let ErrorKind::NotFound = err.kind() && let Some(source_url) = source_url {
                        let hosted_mod_bytes = match reqwest::get(source_url.as_str()).await /* fetch the mod from the source_url */ {
                            Ok(res) => {
                                res.bytes().await? /* get the responses bytes */
                            }
                            Err(err) => {
                                error!("failed to read mod bytes, ignoring mod: {err}");
                                continue;
                            }
                        };
                        match tokio::fs::write(&mod_path, &hosted_mod_bytes).await /* store mod */ {
                            Ok(_) => {
                                let mod_hash = sha2::Sha256::digest(&hosted_mod_bytes); /* hash the mod bytes */
                                *sha256 = Some(hex::encode(mod_hash)) /* set the mod's sha256 field so the hash matches */
                            }
                            Err(err) => {
                                return Err(Error::IO(err));
                            }
                        };
                        continue;
                    } else {
                        error!("failed to read mod file: {err}");
                        continue;
                    }
                }
            };
            let hosted_mod_bytes = if let Some(source_url) = source_url {
                match reqwest::get(source_url.as_str()).await /* fetch the mod from the source_url */ {
                Ok(res) => {
                    Some(res.bytes().await?) /* get the responses bytes */
                }
                Err(err) => {
                    error!("failed to read mod bytes, ignoring mod: {err}");
                    continue;
                }
                }
            } else {
                None
            };
            if if let Some(ref hosted_mod_bytes) = hosted_mod_bytes {
                hosted_mod_bytes != &local_mod_bytes /* check if the local mod matches the hosted mod */
                    || if let Some(sha256) = sha256 {
                        hosted_mod_bytes != &*sha256 /* check if the configured sha256 matches the hosted mod */
                    } else {
                        false
                    }
            } else {
                false
            } {
                let hosted_mod_bytes = hosted_mod_bytes.unwrap();
                match tokio::fs::write(&mod_path, &hosted_mod_bytes).await /* store mod */ {
                    Ok(_) => {
                        let mod_hash = sha2::Sha256::digest(&hosted_mod_bytes); /* hash the mod bytes */
                        *sha256 = Some(hex::encode(mod_hash)) /* set the mod's sha256 field so the hash matches */
                    }
                    Err(err) => {
                        return Err(Error::IO(err));
                    }
                };
            }
        }
    }
    instance.store().await?;
    Ok(())
}
