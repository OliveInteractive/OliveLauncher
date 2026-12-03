use iced::{
    Alignment, Length,
    advanced::svg,
    widget::{Column, column, container, row, text},
};
use iced_m3::{
    theme::{ColorScheme, Theme},
    widget::{button, card, dialog, switch, text_input},
};

use crate::{
    DELETE_SVG,
    app::{Message, MinecraftMessage},
    utils::minecraft::{Mod, ModProvider},
    views::ViewExt,
};

#[derive(Clone)]
pub enum MinecraftDialog {
    AddInstance {
        theme: Theme,
        name: String,
        minecraft_version: String,
    },
    DeleteInstance {
        theme: Theme,
        name: String,
    },
    EditMods {
        theme: Theme,
        mods: Vec<Mod>,
    },
}

impl ViewExt for MinecraftDialog {
    fn view(&self) -> iced::Element<'_, crate::app::Message> {
        match &self {
            MinecraftDialog::AddInstance {
                theme,
                name,
                minecraft_version,
            } => {
                container(
                    dialog::Dialog::new(
                        dialog::Style::new(theme),
                        column![
                            text_input::TextInput::new("name", name.as_str(), theme)
                                .on_input(|name| Message::Minecraft(
                                    MinecraftMessage::InstanceNameChanged(name)
                                ))
                                .on_submit(Message::Minecraft(
                                    crate::app::MinecraftMessage::AddInstance(
                                        name.clone(),
                                        minecraft_version.clone()
                                    )
                                )) // menu::Menu::new(menu::Style::new(&self.app.0.theme, false), vec![menu::Group{
                                   //     label: Some("meow".into()),
                                   //     items: vec![
                                   //         menu::Item::Button(menu::button::Button {
                                   //             icon: None,
                                   //             label: "meow!".into(),
                                   //             supporting_text: None,
                                   //             action: menu::button::MenuAction::Message { is_selected: false, on_press: None }
                                   //         })
                                   //     ]
                                   // }]),
                        ],
                        vec![
                            dialog::Button {
                                on_press: Some(Message::Minecraft(
                                    crate::app::MinecraftMessage::AddInstance(
                                        name.clone(),
                                        minecraft_version.clone(),
                                    ),
                                )),
                                label: "create".into(),
                                style: button::Style::filled(
                                    theme,
                                    iced_m3::theme::Accent::Primary,
                                ),
                            },
                            dialog::Button {
                                on_press: Some(Message::SetDialog(None)),
                                label: "cancel".into(),
                                style: button::Style::outlined(theme),
                            },
                        ],
                    )
                    .title("Create instance"),
                )
                .style(|_| iced::widget::container::Style::default().background(theme.background()))
                .center(Length::Fill)
                .into()
            }
            MinecraftDialog::DeleteInstance { theme, name } => container(
                dialog::Dialog::new(
                    dialog::Style::new(theme),
                    text!("Confirm that you want to delete the instance '{name}'"),
                    vec![
                        dialog::Button {
                            on_press: None,
                            label: "delete".into(),
                            style: button::Style::filled(theme, iced_m3::theme::Accent::Primary),
                        },
                        dialog::Button {
                            on_press: Some(Message::SetDialog(None)),
                            label: "cancel".into(),
                            style: button::Style::outlined(theme),
                        },
                    ],
                )
                .title("Delete instance"),
            )
            .style(|_| iced::widget::container::Style::default().background(theme.background()))
            .center(Length::Fill)
            .into(),
            MinecraftDialog::EditMods { theme, mods } => {
                let delete_svg = svg::Handle::from_memory(DELETE_SVG);
                let mod_cards: Column<'_, Message> = mods
                    .iter()
                    .map(|instance_mod| {
                        let mod_name = match instance_mod.provider.clone() {
                            ModProvider::Modrinth {
                                identifier,
                                version: _,
                            } => identifier,
                            ModProvider::Hosted {
                                file_name,
                                sha256: _,
                                source_url: _,
                            } => file_name,
                            ModProvider::Curseforge { id, file_id: _ } => id.to_string(),
                        };
                        card(
                            card::Style::filled(theme),
                            row![
                                text(mod_name)
                                    .width(Length::FillPortion(1))
                                    .height(Length::Fill)
                                    .align_y(Alignment::Center),
                                row![
                                    switch(switch::Style::new(theme), instance_mod.enabled),
                                    button::Button::new(
                                        button::Style::filled(
                                            theme,
                                            iced_m3::theme::Accent::Primary
                                        ),
                                        button::Content::Icon(
                                            iced_m3::widget::hybrid_icon::Icon::Svg(
                                                delete_svg.clone()
                                            )
                                        )
                                    )
                                ]
                                .width(Length::FillPortion(1))
                                .align_y(Alignment::Center)
                                .height(Length::Shrink)
                            ]
                            .height(Length::Shrink)
                            .width(Length::Fill),
                        )
                        .width(Length::Fill)
                        .into()
                    })
                    .collect();
                container(
                    dialog::Dialog::new(
                        dialog::Style::new(theme),
                        mod_cards,
                        vec![
                            dialog::Button {
                                on_press: None,
                                label: "create".into(),
                                style: button::Style::filled(
                                    theme,
                                    iced_m3::theme::Accent::Primary,
                                ),
                            },
                            dialog::Button {
                                on_press: Some(Message::SetDialog(None)),
                                label: "cancel".into(),
                                style: button::Style::outlined(theme),
                            },
                        ],
                    )
                    .title("Confirm that you want to log in using microsoft"),
                )
                .style(|_| iced::widget::container::Style::default().background(theme.background()))
                .center(Length::Fill)
                .into()
            }
        }
    }
}
