use auth::AuthDialog;
use iced::{Element, widget::center};
use minecraft::MinecraftDialog;

use crate::app::Message;
use crate::views::ViewExt;
use crate::views::dialog::settings::Settings;

pub mod account_selection;
pub mod auth;
pub mod minecraft;
pub mod settings;

#[derive(Clone)]
pub enum Dialog {
    Settings(Settings),
    Auth(AuthDialog),
    Minecraft(MinecraftDialog),
    AccountSelection(account_selection::AccountSelectionDialog),
}

impl ViewExt for Dialog {
    fn view(&self) -> Element<'_, Message> {
        center(match &self {
            Dialog::Settings(settings) => Some(settings.view()),
            Dialog::Minecraft(minecraft_dialog) => Some(minecraft_dialog.view()),
            Dialog::Auth(auth_dialog) => Some(auth_dialog.view()),
            Dialog::AccountSelection(account_selection) => Some(account_selection.view()),
        })
        .into()
    }
}
