use iced::widget::column;
use iced::{Element, Task};
use iced_m3::theme::{Mode, Theme};
use lighty_launcher::prelude::*;
use std::fs::read;
use url::Url;

#[derive(Clone)]
pub struct App {
    theme: Theme,
    versions: Vec<VersionBuilder>,
}

pub enum Message {
    OpenUrl(Url),
}

pub enum MinecraftMessage {
    AddVersion(VersionBuilder),
    LaunchVersion(usize),
}
pub enum AuthMessage {}

impl Default for App {
    fn default() -> Self {
        let theme = match wallpaper::get() {
            Ok(wallpaper_path) => match read(wallpaper_path) {
                Ok(wallpaper) => match crate::utils::theme::from_image(wallpaper) {
                    Ok(theme) => theme,
                    Err(err) => {
                        error!("failed to get theme from wallpaper: {err}");
                        Theme::default(Mode::Dark)
                    }
                },
                Err(err) => {
                    error!("failed to read wallpaper: {err}");
                    Theme::default(Mode::Dark)
                }
            },
            Err(err) => {
                error!("failed to get wallpaper: {err}");
                Theme::default(Mode::Dark)
            }
        };

        App {
            theme,
            versions: Vec::new(),
        }
    }
}

impl App {
    pub fn view(&self) -> Element<'_, Message> {
        column![].into()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        Task::none()
    }
}
