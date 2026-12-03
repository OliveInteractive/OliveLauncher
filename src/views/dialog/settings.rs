use iced::{
    Alignment, Element, Length,
    widget::{Column, column, container, row, scrollable, space, text},
};
use iced_m3::{
    style,
    theme::{ColorScheme, Theme},
    widget::{
        button::{self, Content},
        button_group, card, connected_button_group, dialog, switch,
    },
};

use crate::{app::Message, views::ViewExt};

#[derive(Clone)]
pub struct Settings {
    pub theme: Theme,
    pub settings: Vec<(String, Setting)>,
}

#[derive(Clone)]
pub enum Setting {
    Boolean(bool),
    MultipleChoice(Vec<String>, String),
    Text(String),
}

impl ViewExt for Settings {
    fn view(&self) -> Element<'_, Message> {
        let settings =
            self.settings
                .iter()
                .map(|(setting_name, setting)| {
                    let setting: Element<'_, Message> = match setting {
                        Setting::Boolean(selected) => {
                            let title: Element<'_, Message> = text!("{}", setting_name)
                                .color(self.theme.on_surface())
                                .size(20.0)
                                .width(Length::FillPortion(2))
                                .align_y(Alignment::Center)
                                .height(Length::Fill)
                                .into();
                            card(
                                card::Style::outlined(&self.theme),
                                row![
                                    title,
                                    column![
                                        switch::Switch::new(switch::Style::new(&self.theme), *selected)
                                            .on_toggle(Message::Settings(
                                                crate::app::SettingsMessage::UpdateSetting(
                                                    setting_name.clone(),
                                                    Setting::Boolean(!selected)
                                                )
                                            ))
                                    ]
                                    .width(Length::FillPortion(1))
                                    .align_x(Alignment::End)
                                ]
                                .align_y(Alignment::Center)
                                .width(Length::Fill),
                            )
                            .width(Length::Fill)
                        }
                        Setting::MultipleChoice(choices, selected) => {
                            let title: Element<'_, Message> = text!("{}", setting_name)
                                .color(self.theme.on_surface())
                                .size(20.0)
                                .width(Length::FillPortion(2))
                                .align_y(Alignment::Center)
                                .height(Length::Fill)
                                .into();
                            card(
                                card::Style::outlined(&self.theme),
                                row![
                                    title,
                                    column![connected_button_group(
                            button::Style::filled(
                                &self.theme,
                                iced_m3::theme::Accent::Primary
                            ),
                            choices
                                .iter()
                                .map(|choice| {

                                    button_group::connected::Button {
                                        content: Content::Label(std::borrow::Cow::Borrowed(choice)),
                                        on_press: Some(Message::Settings(crate::app::SettingsMessage::UpdateSetting(setting_name.clone(), Setting::MultipleChoice(choices.clone(), choice.clone())))),
                                        selected: choice == selected,
                                    }
                                })
                                .collect::<Vec<button_group::connected::Button<'_, Message>>>()
                        )]
                                    .width(Length::FillPortion(1))
                                    .align_x(Alignment::End)
                                ]
                                .align_y(Alignment::Center)
                                .width(Length::Fill),
                            )
                            .width(Length::Fill)
                        }
                        _ => card(card::Style::filled(&self.theme), column![]),
                    }
                    .height(75)
                    .into();
                    setting
                })
                .collect::<Column<'_, Message>>()
                .align_x(Alignment::Center);
        container(dialog::Dialog::new(
            dialog::Style::new(&self.theme),
            scrollable(settings).style(|_, status| style::scrollable(status, &self.theme)),
            vec![dialog::Button {
                on_press: Some(Message::SetDialog(None)),
                label: "close".to_string(),
                style: button::Style::outlined(&self.theme),
            }],
        ))
        .style(|_| iced::widget::container::Style::default().background(self.theme.background()))
        .into()
    }
}

impl Settings {
    pub fn new(theme: Theme, settings: Vec<(String, Setting)>) -> Self {
        Self {
            theme,
            settings: settings,
        }
    }
}
