use iced::Element;

use crate::app::Message;

pub mod dashboard;
pub mod dialog;

pub trait ViewExt {
    fn view(&self) -> Element<'_, Message>;
}
