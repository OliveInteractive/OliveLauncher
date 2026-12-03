use iced::{
    Alignment, Length, never,
    widget::{column, container, rich_text, row, span, text},
};
use iced_m3::{
    theme::{ColorScheme, Theme},
    widget::{button, dialog, text_input},
};

use crate::{
    app::Message,
    views::{ViewExt, dialog::Dialog},
};

#[derive(Clone)]
pub struct AuthDialog {
    pub theme: Theme,
    pub auth_dialog_type: AuthDialogType,
    pub auth_error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum AuthDialogType {
    Offline { username: String },
    Microsoft,
    AuthTypeSelection,
}

impl ViewExt for AuthDialog {
    fn view(&self) -> iced::Element<'_, crate::app::Message> {
        match &self.auth_dialog_type {
            AuthDialogType::AuthTypeSelection => {
                container(dialog::Dialog::new(dialog::Style::new(&self.theme), text!(
                    "Log in using Microsoft or create an offline account"
                ), vec![
                    dialog::Button {
                        on_press: Some(Message::SetDialog(
                            Some(Dialog::Auth(AuthDialog { theme: self.theme.clone(), auth_dialog_type: AuthDialogType::Offline { username: String::new() }, auth_error: None })),
                        )),
                        label: "offline".into(),
                        style: button::Style::filled(
                            &self.theme,
                            iced_m3::theme::Accent::Primary,
                        ),
                    },
                    dialog::Button {
                        on_press: Some(Message::SetDialog(
                            Some(Dialog::Auth(AuthDialog { theme: self.theme.clone(), auth_dialog_type: AuthDialogType::Microsoft, auth_error: None}, )),
                        )),
                        label: "microsoft".into(),
                        style: button::Style::filled(&self.theme, iced_m3::theme::Accent::Primary),
                    },
                ]).title("Log in or create an account")).style(|_| {
                    iced::widget::container::Style::default()
                        .background(self.theme.background())
                }).center(Length::Fill).into()
            }

            AuthDialogType::Microsoft => container(dialog::Dialog::new(
            dialog::Style::new(&self.theme),
            text!(
                "Please confirm that you want to log in using microsoft.\nDoing so will open the authentication website and copy your device-code to your clipboard. Paste it when prompted to."
            ),
            vec![
                dialog::Button {
                    on_press: Some(Message::Auth(
                        crate::app::AuthMessage::OpenMicrosoftAuth,
                    )),
                    label: "confirm".into(),
                    style: button::Style::filled(
                        &self.theme,
                        iced_m3::theme::Accent::Primary,
                    ),
                },
                dialog::Button {
                    on_press: Some(Message::SetDialog(None)),
                    label: "cancel".into(),
                    style: button::Style::outlined(&self.theme),
                },
            ],
        ).title("Log in using your Microsoft account")).style(|_| {
            iced::widget::container::Style::default()
                .background(self.theme.background())
        }).center(Length::Fill).into(),

        AuthDialogType::Offline {username} => container(dialog::Dialog::new(
            dialog::Style::new(&self.theme),
            column![
            row![
                text_input::TextInput::new("username", &username, &self.theme)
                    .on_input(|username| Message::Auth(
                        crate::app::AuthMessage::UsernameContentChanged(username)
                    ))
                    .on_submit_maybe(if username.len() >= 3 && username.len() <= 16 {
                        Some(Message::Auth(crate::app::AuthMessage::ProcessOfflineAuth))
                    } else {
                        None
                    })
                    .width(400),
                rich_text![
                    span(username.len()).color(
                        if username.len() > 16 || username.len() < 3 {
                            self.theme.error()
                        } else {
                            self.theme.primary()
                        }
                    ),
                    span("/16").color(self.theme.on_surface())
                ]
                .on_link_click(never)
                .height(50)
                .width(50)
                .align_x(Alignment::End)
                .align_y(Alignment::Center),
            ]
            .height(50),
            if let Some(ref account_creation_error) = self.auth_error {
                Some(text!("{}", account_creation_error).color(self.theme.error()))
            } else {
                None
            },
            ],
            vec![
                dialog::Button {
                    on_press: Some(Message::Auth(crate::app::AuthMessage::ProcessOfflineAuth)),
                    label: "submit".into(),
                    style: button::Style::filled(
                        &self.theme,
                        iced_m3::theme::Accent::Primary,
                    ),
                },
                dialog::Button {
                    on_press: Some(Message::SetDialog(None)),
                    label: "cancel".into(),
                    style: button::Style::outlined(&self.theme),
                },
            ],
        ).title("Create offline account")).style(|_| {
            iced::widget::container::Style::default()
                .background(self.theme.background())
        }).center(Length::Fill).into(),
    }
    }
}
