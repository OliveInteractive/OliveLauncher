use iced::{
    Length, Pixels,
    advanced::svg,
    widget::{center_x, container, scrollable},
};
use iced_m3::{
    theme::{ColorScheme, Theme},
    widget::{button, dialog, menu},
};
use lighty_launcher::{UserProfile, auth::AuthProvider};

use crate::{
    ADD_SVG, MICROSOFT_SVG, OFFLINE_SVG, PERSON_SVG,
    app::{AuthMessage, Message},
    views::{
        ViewExt,
        dialog::{Dialog, auth::AuthDialog},
    },
};

#[derive(Clone)]
pub struct AccountSelectionDialog {
    pub accounts: Vec<UserProfile>,
    pub selected_account: Option<usize>,
    pub theme: Theme,
}

impl ViewExt for AccountSelectionDialog {
    fn view(&self) -> iced::Element<'_, crate::app::Message> {
        let offline_svg = svg::Handle::from_memory(OFFLINE_SVG);
        let microsoft_svg = svg::Handle::from_memory(MICROSOFT_SVG);
        let person_svg = svg::Handle::from_memory(PERSON_SVG);
        let add_svg = svg::Handle::from_memory(ADD_SVG);
        let mut items: Vec<menu::Item<'_, Message>> = self
            .accounts
            .iter()
            .enumerate()
            .map(|(index, account)| {
                menu::Item::Button(menu::button::Button {
                    icon: Some(iced_m3::widget::hybrid_icon::Icon::Svg(
                        match account.provider {
                            AuthProvider::Offline => offline_svg.clone(),
                            AuthProvider::Microsoft {
                                client_id: _,
                                refresh_token: _,
                            } => microsoft_svg.clone(),
                            _ => person_svg.clone(),
                        },
                    )),
                    label: account.username.clone().into(),
                    supporting_text: None,
                    action: menu::button::MenuAction::Message {
                        is_selected: if let Some(ref selected_account) = self.selected_account
                            && *selected_account == index
                        {
                            true
                        } else {
                            false
                        },
                        on_press: Some(iced_m3::widget::Action::Direct(Message::Auth(
                            AuthMessage::AccountSelected(index),
                        ))),
                    },
                })
            })
            .collect();

        items.push(menu::Item::Button(menu::button::Button {
            icon: Some(iced_m3::widget::hybrid_icon::Icon::Svg(add_svg)),
            label: "add account".into(),
            supporting_text: None,
            action: menu::button::MenuAction::Message {
                is_selected: false,
                on_press: Some(iced_m3::widget::Action::Direct(Message::SetDialog(Some(
                    Dialog::Auth(AuthDialog {
                        theme: self.theme.clone(),
                        auth_error: None,
                        auth_dialog_type: super::auth::AuthDialogType::AuthTypeSelection,
                    }),
                )))),
            },
        }));
        container(
            dialog::Dialog::new(
                dialog::Style::new(&self.theme),
                center_x(
                    scrollable(
                        menu::Menu::new(
                            menu::Style::new(&self.theme, true),
                            vec![menu::Group { label: None, items }],
                        )
                        .width(Pixels(340.0)),
                    )
                    .style(|_, status| iced_m3::style::scrollable(status, &self.theme)),
                ),
                vec![dialog::Button {
                    on_press: if self.selected_account.is_some() {
                        Some(Message::SetDialog(None))
                    } else {
                        None
                    },
                    label: "cancel".into(),
                    style: button::Style::outlined(&self.theme),
                }],
            )
            .width(400.0)
            .title("Select an account"),
        )
        .style(|_| iced::widget::container::Style::default().background(self.theme.background()))
        .center(Length::Fill)
        .into()
    }
}
