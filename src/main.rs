#[macro_use]
extern crate log;

mod app;
mod error;
mod utils;
mod views;

use std::sync::LazyLock;

use directories::ProjectDirs;

use crate::utils::config::get_project_dirs;

pub static PROJECT_DIRS: LazyLock<ProjectDirs> = LazyLock::new(get_project_dirs);

/* SVGs */
pub static PERSON_SVG: &'static [u8] = include_bytes!("../assets/icons/person.svg");
pub static ADD_SVG: &'static [u8] = include_bytes!("../assets/icons/add.svg");
pub static ARROW_BACK_SVG: &'static [u8] = include_bytes!("../assets/icons/arrow_back.svg");
pub static ARROW_FORWARD_SVG: &'static [u8] = include_bytes!("../assets/icons/arrow_forward.svg");
pub static COPY_TO_CLIPBOARD_SVG: &'static [u8] =
    include_bytes!("../assets/icons/copy_to_clipboard.svg");
pub static DELETE_SVG: &'static [u8] = include_bytes!("../assets/icons/delete.svg");
pub static MICROSOFT_SVG: &'static [u8] = include_bytes!("../assets/icons/microsoft.svg");
pub static OFFLINE_SVG: &'static [u8] = include_bytes!("../assets/icons/offline.svg");
pub static SETTINGS_SVG: &'static [u8] = include_bytes!("../assets/icons/settings.svg");

fn setup_logger() {
    let log_file = match fern::log_file(PROJECT_DIRS.data_dir().join("latest.log")) {
        Ok(log_file) => Some(log_file),
        Err(err) => {
            println!("failed to open log file, continuing without it: {err}");
            None
        }
    };
    let log_dispatch = fern::Dispatch::new()
        .format(|out, message, record| {
            out.finish(format_args!(
                "[{} {} {}] {}",
                humantime::format_rfc3339_seconds(std::time::SystemTime::now()),
                record.level(),
                record.target(),
                message
            ))
        })
        .level(log::LevelFilter::Info)
        .chain(std::io::stdout());
    match if let Some(log_file) = log_file {
        log_dispatch.chain(log_file)
    } else {
        log_dispatch
    }
    .filter(|metadata| {
        metadata.target() != "wgpu_hal::vulkan"
            && metadata.target() != "zbus::connection::handshake::common"
            && metadata.target() != "tracing::span"
            && metadata.target() != "wgpu_hal::gles::egl"
            && metadata.target() != "iced_wgpu::window::compositor"
            && metadata.target() != "wgpu_hal::gles::adapter"
            && metadata.target() != "iced_winit"
            && metadata.target() != "wgpu_hal::vulkan::instance"
    })
    .apply()
    {
        Ok(_) => {}
        Err(err) => {
            println!("failed to dispatch logger, continuing without it: {err}");
        }
    };
}

fn main() -> iced::Result {
    let dirs = vec![PROJECT_DIRS.data_dir(), PROJECT_DIRS.config_dir()];
    for dir in dirs {
        match std::fs::create_dir_all(dir) {
            Ok(_) => {}
            Err(err) => {
                error!("failed to create directory at {}: {err}", dir.display())
            }
        };
    }
    setup_logger();
    iced::application(app::App::default, app::App::update, app::App::view)
        .subscription(app::App::subscription)
        .run()
}
