#[macro_use]
extern crate log;

mod app;
mod error;
mod utils;

use std::sync::LazyLock;

static PROJECT_DIRS: LazyLock<directories::ProjectDirs> =
    LazyLock::new(utils::config::get_project_dirs);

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
        std::fs::create_dir_all(dir)
            .expect(format!("failed to create directory: {}", dir.display()).as_str())
    }
    setup_logger();
    iced::application(app::App::default, app::App::update, app::App::view).run()
}
