use std::collections::HashMap;

use iced::{
    Alignment, Element, Length, never,
    widget::{
        bottom_right, center, center_x, column, container, rich_text, space, span, svg, text,
    },
};
use iced_m3::{
    theme::{ColorScheme, Theme},
    widget::{
        Action,
        button::{self, Content},
        button_group::connected,
        card, connected_button_group, fab_menu,
        hybrid_icon::Icon,
        progress_bar,
    },
};
use iced_mc_skin::{ArmVariant, widget::skin_view};
use lighty_launcher::UserProfile;

use crate::{
    ADD_SVG, ARROW_BACK_SVG, ARROW_FORWARD_SVG, COPY_TO_CLIPBOARD_SVG, DELETE_SVG, MICROSOFT_SVG,
    OFFLINE_SVG, PERSON_SVG,
    app::{Message, MinecraftMessage},
    utils::minecraft::Instance,
    views::{
        ViewExt,
        dialog::{
            Dialog,
            account_selection::AccountSelectionDialog,
            auth::{AuthDialog, AuthDialogType},
            minecraft::MinecraftDialog::{self, EditMods},
        },
    },
};

#[derive(Clone)]
pub struct Dashboard {
    pub theme: Theme,
    pub accounts: Vec<UserProfile>,
    pub selected_account: Option<usize>,
    pub selected_instance: usize,
    pub launched_instances: HashMap<String, u32>,
    pub launch_error: Option<String>,
    pub install_progress: Option<f32>,
    pub skin: Option<(iced_mc_skin::Skin, ArmVariant)>,
    pub instances: Vec<(Instance, bool)>,
}

impl Dashboard {
    pub fn new(
        theme: Theme,
        accounts: Vec<UserProfile>,
        selected_account: Option<usize>,
        selected_instance: usize,
        launched_instances: HashMap<String, u32>,
        skin: Option<(iced_mc_skin::Skin, ArmVariant)>,
        instances: Vec<(Instance, bool)>,
    ) -> Self {
        Self {
            theme,
            accounts,
            selected_account,
            launched_instances,
            selected_instance,
            launch_error: None,
            install_progress: None,
            skin,
            instances,
        }
    }
}

impl ViewExt for Dashboard {
    fn view(&self) -> Element<'_, Message> {
        let arrow_forward_svg = svg::Handle::from_memory(ARROW_FORWARD_SVG);
        let arrow_back_svg = svg::Handle::from_memory(ARROW_BACK_SVG);
        let copy_svg = svg::Handle::from_memory(COPY_TO_CLIPBOARD_SVG);
        let _offline_svg = svg::Handle::from_memory(OFFLINE_SVG);
        let _microsoft_svg = svg::Handle::from_memory(MICROSOFT_SVG);
        let person_svg = svg::Handle::from_memory(PERSON_SVG);
        let _delete_svg = svg::Handle::from_memory(DELETE_SVG);
        let add_svg = svg::Handle::from_memory(ADD_SVG);
        let _auth_dialog = AuthDialog {
            theme: self.theme.clone(),
            auth_error: None,
            auth_dialog_type: AuthDialogType::AuthTypeSelection,
        };
        let content: Element<'_, Message> = if !self.accounts.is_empty() {
            if let Some(ref selected_profile) = self.selected_account {
                let skin_section: Element<'_, Message> = if let Some(ref skin) = self.skin {
                    skin_view(&skin.0)
                        .arm_variant(skin.1)
                        .width(300)
                        .height(400)
                        .animation_mode(iced_mc_skin::AnimationMode::Idle)
                        .into()
                } else {
                    container(column![
                        text!("loading skin")
                            .color(self.theme.on_background())
                            .width(Length::Fill)
                            .center()
                            .size(30.0),
                        progress_bar::ProgressBar::new(progress_bar::Style::new(&self.theme)),
                    ])
                    .center_y(400)
                    .center_x(300)
                    .into()
                };
                let center_content: Element<'_, Message> = if self.instances[self.selected_instance]
                    .1
                {
                    container(progress_bar(progress_bar::Style::new(&self.theme))).into()
                } else if self
                    .launched_instances
                    .get(&self.instances[self.selected_instance].0.name)
                    .is_some()
                {
                    button::Button::new(
                        button::Style::filled(&self.theme, iced_m3::theme::Accent::Tertiary),
                        button::Content::Label("quit game".into()),
                    )
                    .size(button::Size::medium())
                    .on_press(Message::Minecraft(MinecraftMessage::QuitInstance(
                        self.instances[self.selected_instance].0.name.clone(),
                    )))
                    .into()
                } else {
                    column![
                        if let Some(ref launch_error) = self.launch_error {
                            Some(text!("launch failed: {}", launch_error).color(self.theme.error()))
                        } else {
                            None
                        },
                        column![
                            connected_button_group(
                                button::Style::filled(&self.theme, iced_m3::theme::Accent::Primary),
                                vec![
                                    connected::Button {
                                        content: Content::Icon(Icon::Svg(arrow_back_svg)),
                                        on_press: if self.selected_instance > 0
                                            && self.selected_instance < self.instances.len()
                                        {
                                            Some(Message::Minecraft(
                                                MinecraftMessage::SelectInstance(
                                                    self.selected_instance - 1,
                                                ),
                                            ))
                                        } else {
                                            None
                                        },
                                        selected: false,
                                    },
                                    connected::Button {
                                        content: Content::Label(
                                            format!(
                                                "launch '{}'",
                                                self.instances[self.selected_instance].0.name
                                            )
                                            .into(),
                                        ),
                                        on_press: Some(Message::Minecraft(
                                            MinecraftMessage::LaunchInstance(
                                                self.selected_instance
                                            ),
                                        )),
                                        selected: false,
                                    },
                                    connected::Button {
                                        content: Content::Icon(Icon::Svg(arrow_forward_svg)),
                                        on_press: if self.selected_instance
                                            < self.instances.len() - 1
                                        {
                                            Some(Message::Minecraft(
                                                MinecraftMessage::SelectInstance(
                                                    self.selected_instance + 1,
                                                ),
                                            ))
                                        } else {
                                            None
                                        },
                                        selected: false,
                                    },
                                ],
                            )
                            .size(connected::Size::medium()),
                        ]
                        .align_x(Alignment::Center)
                    ]
                    .into()
                };

                column![
                    /* |-top-content-| */
                    /* |#############| */
                    /* |#############| */
                    center_x(column![
                        rich_text![
                            span("Welcome back, ").color(self.theme.on_background()),
                            span(&self.accounts[selected_profile.clone()].username)
                                .color(self.theme.primary()),
                            span(".").color(self.theme.on_background()),
                        ]
                        .on_link_click(never)
                        .size(30.0),
                    ])
                    .align_top(Length::Shrink),
                    /* |################| */
                    /* |-center-content-| */
                    /* |################| */
                    center(
                        card(
                            card::Style::outlined(&self.theme),
                            column![center_content, skin_section].align_x(Alignment::Center)
                        )
                        .width(Length::Shrink)
                        .height(Length::Shrink)
                    ),
                    bottom_right(fab_menu::FABMenu::new(
                        fab_menu::Style::new(&self.theme, iced_m3::theme::Accent::Primary),
                        vec![
                            fab_menu::Item {
                                on_press: Action::Direct(Message::SetDialog(Some(
                                    Dialog::AccountSelection(AccountSelectionDialog {
                                        theme: self.theme.clone(),
                                        accounts: self.accounts.clone(),
                                        selected_account: self.selected_account.clone(),
                                    })
                                ))),
                                label: "switch account".into(),
                                icon: Icon::Svg(person_svg)
                            },
                            fab_menu::Item {
                                on_press: Action::Direct(Message::SetDialog(Some(
                                    Dialog::Minecraft(MinecraftDialog::AddInstance {
                                        theme: self.theme.clone(),
                                        name: String::new(),
                                        minecraft_version: String::new()
                                    })
                                ))),
                                label: "create instance".into(),
                                icon: Icon::Svg(add_svg)
                            },
                            fab_menu::Item {
                                on_press: Action::Direct(Message::SetDialog(Some(
                                    Dialog::Minecraft(EditMods {
                                        theme: self.theme.clone(),
                                        mods: self.instances[self.selected_instance].0.mods.clone()
                                    })
                                ))),
                                label: "edit mods".into(),
                                icon: Icon::Svg(copy_svg)
                            },
                        ],
                        None
                    ))
                    .padding(10.0)
                    .height(Length::Shrink)
                ]
                .into()
            } else {
                space().into()
            }
        } else {
            column![
                text!("Oops, looks like you're not signed in!")
                    .size(30.0)
                    .align_y(Alignment::Start)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                center(
                    button::Button::new(
                        button::Style::filled(&self.theme, iced_m3::theme::Accent::Primary),
                        button::Content::Label("sign in or create an account".into())
                    )
                    .on_press(Message::SetDialog(Some(Dialog::Auth(AuthDialog {
                        theme: self.theme.clone(),
                        auth_dialog_type: AuthDialogType::AuthTypeSelection,
                        auth_error: None,
                    }))))
                    .size(button::Size::medium())
                ),
            ]
            .into()
        };
        column![content]
            .height(Length::Fill)
            .width(Length::Fill)
            .into()
    }
}
