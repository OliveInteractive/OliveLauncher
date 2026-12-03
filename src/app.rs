use iced::advanced::svg;
use iced::futures::channel::mpsc::{self, Sender};
use iced::futures::{FutureExt, StreamExt};
use iced::task::{Never, Sipper, sipper};
use iced::widget::{column, container};
use iced::{Alignment, Element, Length, Subscription, Task};
use iced_m3::theme::{ColorScheme, Mode, Theme};
use iced_m3::widget::{Action, fab};
use iced_mc_skin::{ArmVariant, Skin};
use itertools::Itertools;
use lighty_launcher::prelude::*;
use secrecy::{ExposeSecret, SecretString};
use std::collections::{HashMap, VecDeque};
use std::fs::{create_dir_all, read};
use std::io::ErrorKind;
use std::path::PathBuf;
use std::process::abort;

use crate::error::Error;
use crate::utils::auth::{OfflineAccount, OfflineAccounts};
use crate::utils::config::{Config, UiMode};
use crate::utils::minecraft::Instance;
use crate::views::ViewExt;
use crate::views::dialog::Dialog;
use crate::views::dialog::account_selection::AccountSelectionDialog;
use crate::views::dialog::auth::AuthDialogType;
use crate::views::dialog::minecraft::MinecraftDialog;
use crate::views::dialog::settings::Setting;
use crate::{PROJECT_DIRS, SETTINGS_SVG};

const SERVICE: &str = "olivelauncher";
const ACCOUNT: &str = "microsoft_refresh_token";
const AZURE_CLIENT_ID: &str = "fixme"; /* mojang rejected our project client ID application, so microsoft auth does not work right now :3c */

#[derive(Clone)]
pub struct App {
    pub theme: Theme,
    pub instances: Vec<(Instance, bool)>,
    pub view: View,
    pub accounts: Vec<UserProfile>,
    pub selected_account: Option<usize>,
    pub minecraft_event_bus: EventBus,
    pub selected_instance: usize,
    pub launched_instances: HashMap<String, u32>,
    pub minecraft_console_output: HashMap<String, Vec<String>>,
    pub dialog: Option<Dialog>,
    pub conf: Config,
}

#[derive(Clone)]
pub enum View {
    Dashboard(crate::views::dashboard::Dashboard),
    None,
}

#[derive(Clone)]
pub enum Message {
    SetView(View),
    Minecraft(MinecraftMessage),
    Auth(AuthMessage),
    Settings(SettingsMessage),
    LauncherEventReceived(LauncherEvent),
    SetDialog(Option<Dialog>),
    GotSkin(Skin, ArmVariant),
    CopyToClipboard(String),
    Never,
}

#[derive(Clone)]
pub enum LauncherEvent {
    Ready(Sender<EventBus>),
    EventReceived(Event),
}

#[derive(Clone)]
pub enum MinecraftMessage {
    ClearLogs(String),
    AddInstance(String, String),
    InstanceNameChanged(String),
    LaunchInstance(usize),
    LaunchFailed(String),
    SelectInstance(usize),
    QuitInstance(String),
}

#[derive(Clone)]
pub enum SettingsMessage {
    UpdateSetting(String, Setting),
}

#[derive(Clone)]
pub enum AuthMessage {
    UsernameContentChanged(String),
    OpenMicrosoftAuth,
    SignedIn(UserProfile),
    AccountSelected(usize),
    ProcessOfflineAuth,
    SignInFailed(String),
}

impl View {
    fn view(&self, theme: Theme) -> Element<'_, Message> {
        container(match self {
            View::Dashboard(dashboard) => dashboard.view(),
            View::None => column![].into(),
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| iced::widget::container::Style::default().background(theme.background()))
        .into()
    }
}

impl Default for App {
    fn default() -> Self {
        AppState::init("olive").unwrap();
        let conf = Config::get().unwrap();
        let mode = match conf.ui_mode {
            UiMode::Dark => Mode::Dark,
            UiMode::Light => Mode::Light,
        };
        let mut theme = match wallpaper::get() {
            Ok(wallpaper_path) => match read(wallpaper_path) {
                Ok(wallpaper) => match crate::utils::theme::from_image(wallpaper) {
                    Ok(theme) => theme,
                    Err(err) => {
                        error!("failed to get theme from wallpaper: {err}");
                        Theme::default(mode)
                    }
                },
                Err(err) => {
                    error!("failed to read wallpaper: {err}");
                    Theme::default(mode)
                }
            },
            Err(err) => {
                error!("failed to get wallpaper: {err}");
                Theme::default(mode)
            }
        };
        theme.mode = mode;
        let event_bus = EventBus::new(1000);
        let auth_event_bus = event_bus.clone();
        let accounts = if let Some(refresh_token) = load_refresh_token() {
            let mut auth = MicrosoftAuth::new(AZURE_CLIENT_ID);
            let (sender, receiver) = std::sync::mpsc::channel();
            std::thread::spawn(async move || {
                let profile = match auth
                    .authenticate_with_refresh_token(&refresh_token, Some(&auth_event_bus))
                    .await
                {
                    Ok(profile) => {
                        info!("reauthenticated using refresh token");
                        vec![profile]
                    }
                    Err(err) => {
                        error!("failed to authenticate using refresh token: {err}");
                        vec![]
                    }
                };
                match sender.send(profile) {
                    Ok(_) => {}
                    Err(err) => {
                        error!("failed to send authenticated user profile to main thread: {err}")
                    }
                };
            });
            match receiver.recv() {
                Ok(profile) => profile,
                Err(err) => {
                    error!(
                        "failed to receive authenticated user profile from authentication thread: {err}"
                    );
                    vec![]
                }
            }
        } else if let Ok(offline_accounts) = OfflineAccounts::get() {
            offline_accounts
                .0
                .into_iter()
                .map(|offline_account| {
                    UserProfile::offline(offline_account.username, offline_account.uuid)
                })
                .collect()
        } else {
            vec![]
        };
        let instances_path = PROJECT_DIRS.data_dir().join("instances");
        create_dir_all(&instances_path).unwrap();
        let instance_dir = match std::fs::read_dir(&instances_path) {
            Ok(instance_dir) => {
                let mut instance_dir = instance_dir
                    .map(|dir_entry| match dir_entry {
                        Ok(dir_entry) => dir_entry.path(),
                        Err(err) => {
                            error!("failed to read instances directory: {err}");
                            abort()
                        }
                    })
                    .collect::<Vec<PathBuf>>();
                if instance_dir.len() == 0 {
                    std::thread::spawn(async || Instance::default().store().await.unwrap());
                    instance_dir.push(Instance::default().game_dirs);
                }
                instance_dir
            }
            Err(err) => {
                error!("failed to read contents of instances directory: {err}");
                abort()
            }
        };
        let instance_data = instance_dir
            .iter()
            .map(|instance_path| {
                match std::fs::read_to_string(instance_path.join("instance.toml")) {
                    Ok(instance_file) => (toml::from_str(&instance_file).unwrap(), false),
                    Err(err) => match err.kind() {
                        ErrorKind::NotFound => {
                            let instance_name = instance_path
                                .file_name()
                                .unwrap()
                                .to_os_string()
                                .into_string()
                                .unwrap();
                            let (sender, receiver) = std::sync::mpsc::channel::<Instance>();
                            tokio::spawn(async move {
                                let mut instance_data = Instance::default();
                                instance_data.name = instance_name;
                                instance_data.game_dirs.set_file_name(&instance_data.name);
                                instance_data.runtime_dir.set_file_name(&instance_data.name);
                                instance_data.store().await.unwrap();
                                sender.send(instance_data).unwrap()
                            });
                            let instance_data = receiver.recv().unwrap();
                            (instance_data, false)
                        }
                        _ => {
                            panic!()
                        }
                    },
                }
            })
            .collect();
        let mut app = App {
            theme,
            instances: instance_data,
            view: View::None,
            accounts: accounts.clone(),
            selected_account: None,
            minecraft_event_bus: event_bus,
            selected_instance: 0,
            launched_instances: HashMap::new(),
            minecraft_console_output: HashMap::new(),
            dialog: None,
            conf,
        };

        if !accounts.is_empty() {
            if accounts.len() > 1 {
                app.dialog = Some(Dialog::AccountSelection(AccountSelectionDialog {
                    theme: app.theme.clone(),
                    accounts: accounts.clone(),
                    selected_account: app.selected_account.clone(),
                }));
            } else {
                app.selected_account = Some(0);
            }
        }
        app.view = View::Dashboard(crate::views::dashboard::Dashboard::new(
            app.theme.clone(),
            app.accounts.clone(),
            app.selected_account,
            app.selected_instance,
            app.launched_instances.clone(),
            None,
            app.instances.clone(),
        ));
        app
    }
}

impl App {
    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::run(listen_for_launcher_events).map(Message::LauncherEventReceived)
    }
    pub fn view(&self) -> Element<'_, Message> {
        let settings_svg = svg::Handle::from_memory(SETTINGS_SVG);

        column![if let Some(ref dialog) = self.dialog {
            Some(dialog.view())
        } else {
            Some(
                container(column![
                    container(fab::Fab::new(
                        fab::Style::outlined(&self.theme),
                        fab::Content::Reguar {
                            icon: iced_m3::widget::hybrid_icon::Icon::Svg(settings_svg),
                        },
                        Action::Direct(if let Some(Dialog::Settings(_)) = self.dialog {
                            Message::SetDialog(None)
                        } else {
                            Message::SetDialog(Some(Dialog::Settings(
                                crate::views::dialog::settings::Settings::new(
                                    self.theme.clone(),
                                    vec![
                                        (
                                            "ui mode".to_string(),
                                            crate::views::dialog::settings::Setting::MultipleChoice(
                                                vec!["light".to_string(), "dark".to_string()],
                                                match self.conf.ui_mode {
                                                    UiMode::Dark => "dark".to_string(),
                                                    UiMode::Light => "light".to_string(),
                                                },
                                            ),
                                        ),
                                        (
                                            "security checks".to_string(),
                                            crate::views::dialog::settings::Setting::Boolean(
                                                self.conf.security_checks,
                                            ),
                                        ),
                                    ],
                                ),
                            )))
                        }),
                    ))
                    .align_x(Alignment::End)
                    .align_y(Alignment::Start)
                    .width(Length::Fill),
                    self.view.view(self.theme.clone())
                ])
                .style(|_| {
                    iced::widget::container::Style::default().background(self.theme.background())
                })
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            )
        },]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Settings(settings_message) => match settings_message {
                SettingsMessage::UpdateSetting(setting_name, changed_setting) => {
                    if let Some(Dialog::Settings(ref mut settings)) = self.dialog {
                        settings.settings.iter_mut().for_each(|setting| {
                            if setting.0 == setting_name {
                                setting.1 = changed_setting.clone();
                                match setting_name.as_str() {
                                    "ui mode" => {
                                        if let Setting::MultipleChoice(_, selected) =
                                            changed_setting.clone()
                                        {
                                            match selected.as_str() {
                                                "light" => {
                                                    self.conf.ui_mode = UiMode::Light;
                                                    self.theme.mode = Mode::Light;
                                                }
                                                "dark" => {
                                                    self.conf.ui_mode = UiMode::Dark;
                                                    self.theme.mode = Mode::Dark;
                                                }
                                                _ => {}
                                            }
                                            settings.theme = self.theme.clone();
                                            if let View::Dashboard(ref mut dashboard) = self.view {
                                                dashboard.theme = self.theme.clone();
                                            }
                                        }
                                    }
                                    "security checks" => {
                                        if let Setting::Boolean(security_checks) =
                                            changed_setting.clone()
                                        {
                                            self.conf.security_checks = security_checks;
                                        }
                                    }
                                    _ => {}
                                }
                                self.conf.write().unwrap();
                            }
                        });
                    }

                    Task::none()
                }
            },

            Message::SetDialog(dialog) => {
                self.dialog = dialog;
                Task::none()
            }
            Message::CopyToClipboard(content) => {
                let mut clipboard = arboard::Clipboard::new().unwrap();
                clipboard.set_text(content).unwrap();
                Task::none()
            }
            Message::LauncherEventReceived(event) => {
                match event {
                    LauncherEvent::Ready(mut sender) => {
                        match sender.try_send(self.minecraft_event_bus.clone()) {
                            Ok(_) => {}
                            Err(err) => {
                                error!("failed to send event bus to event listener: {err}");
                            }
                        }
                    }

                    LauncherEvent::EventReceived(event) => match event {
                        Event::Auth(auth_event) => match auth_event {
                            AuthEvent::AlreadyAuthenticated {
                                provider: _,
                                username: _,
                            } => {}
                            AuthEvent::AuthenticationFailed {
                                provider: _,
                                error: _,
                            } => {}
                            AuthEvent::AuthenticationInProgress {
                                provider: _,
                                step: _,
                            } => {}
                            AuthEvent::AuthenticationStarted { provider: _ } => {}
                            AuthEvent::AuthenticationSuccess {
                                provider: _,
                                username: _,
                                uuid: _,
                            } => {}
                        },
                        Event::ConsoleOutput(console_output) => {
                            if let Some(instance_output) = self
                                .minecraft_console_output
                                .get_mut(&console_output.instance_name)
                            {
                                instance_output.push(console_output.line);
                            } else {
                                self.minecraft_console_output.insert(
                                    console_output.instance_name,
                                    vec![console_output.line],
                                );
                            }
                        }
                        Event::Core(_core_event) => {}
                        Event::InstanceDeleted(_instance_deleted) => {}
                        Event::InstanceLaunched(_instance_launched) => {}
                        Event::InstanceWindowAppeared(instance_window_appeared) => {
                            if let View::Dashboard(ref mut dashboard) = self.view
                                && let Some(ref mut instance) =
                                    dashboard.instances.iter_mut().find(|instance| {
                                        instance.0.name == instance_window_appeared.instance_name
                                    })
                            {
                                instance.1 = false;
                            } else {
                                return Task::none();
                            };

                            self.launched_instances.insert(
                                instance_window_appeared.instance_name,
                                instance_window_appeared.pid,
                            );
                        }
                        Event::InstanceExited(instance_exited) => {
                            if let View::Dashboard(ref mut dashboard) = self.view {
                                dashboard
                                    .launched_instances
                                    .remove(&instance_exited.instance_name);
                            }
                        }
                        Event::Java(_java_event) => {}
                        Event::Loader(_loader_event) => {}
                        Event::Modloader(_modloader_event) => {}
                        Event::Launch(launch_event) => match launch_event {
                            LaunchEvent::InstallCompleted {
                                version: _,
                                total_bytes: _,
                            } => {
                                if let View::Dashboard(ref mut dashboard) = self.view {
                                    dashboard.install_progress = None;
                                }
                            }
                            LaunchEvent::InstallProgress { bytes: _ } => {}
                            LaunchEvent::InstallStarted {
                                version: _,
                                total_bytes: _,
                            } => {}
                            LaunchEvent::IsInstalled { version: _ } => {}
                            LaunchEvent::Launched { version: _, pid: _ } => {}
                            LaunchEvent::ProcessExited {
                                pid: _,
                                exit_code: _,
                            } => {}
                            LaunchEvent::Launching { version: name } => {
                                let ref mut launching = if let View::Dashboard(ref mut dashboard) =
                                    self.view
                                    && let Some(instance) = dashboard
                                        .instances
                                        .iter()
                                        .find(|instance| instance.0.name == name)
                                {
                                    instance.1
                                } else {
                                    return Task::none();
                                };

                                *launching = true;
                            }
                            LaunchEvent::NotLaunched {
                                version: _,
                                error: _,
                            } => {}
                            LaunchEvent::ProcessOutput {
                                pid: _,
                                stream: _,
                                line: _,
                            } => {}
                        },
                    },
                }
                Task::none()
            }
            Message::SetView(view) => {
                self.view = view;
                Task::none()
            }
            Message::GotSkin(skin, arm_variant) => {
                if let View::Dashboard(ref mut dashboard) = self.view {
                    dashboard.skin = Some((skin, arm_variant));
                };
                Task::none()
            }
            Message::Auth(auth_message) => match auth_message {
                AuthMessage::AccountSelected(index) => {
                    if let View::Dashboard(ref mut dashboard) = self.view {
                        dashboard.selected_account = Some(index);

                        let selected_account =
                            dashboard.accounts.clone()[dashboard.selected_account.unwrap()].clone();
                        Task::done(Message::SetDialog(None)).chain(
                            Task::future(crate::utils::minecraft::get_skin(selected_account)).map(
                                |skin| match skin {
                                    Ok(skin) => Message::GotSkin(skin.0, skin.1),
                                    Err(_err) => {
                                        todo!()
                                    }
                                },
                            ),
                        )
                    } else {
                        Task::none()
                    }
                }
                AuthMessage::ProcessOfflineAuth => {
                    if let Some(ref dialog) = self.dialog
                        && let Dialog::Auth(auth_dialog) = &dialog
                        && let AuthDialogType::Offline { username } = &auth_dialog.auth_dialog_type
                    {
                        Task::future(
                            authenticate_offline(
                                OfflineAuth::new(username),
                                self.minecraft_event_bus.clone(),
                            )
                            .map(|auth_res| match auth_res {
                                Ok(user_profile) => {
                                    Message::Auth(AuthMessage::SignedIn(user_profile))
                                }
                                Err(err) => {
                                    error!("{}", err);
                                    Message::Auth(AuthMessage::SignInFailed(err.to_string()))
                                }
                            }),
                        )
                    } else {
                        Task::none()
                    }
                }
                AuthMessage::UsernameContentChanged(username) => {
                    if let Some(ref mut dialog) = self.dialog
                        && let Dialog::Auth(auth_dialog) = dialog
                        && let AuthDialogType::Offline {
                            username: dialog_username,
                        } = &mut auth_dialog.auth_dialog_type
                    {
                        *dialog_username = username;
                    }
                    Task::none()
                }
                AuthMessage::OpenMicrosoftAuth => Task::future(
                    authenticate_microsoft(self.minecraft_event_bus.clone()).map(|auth_res| {
                        match auth_res {
                            Ok(user_profile) => Message::Auth(AuthMessage::SignedIn(user_profile)),
                            Err(err) => Message::Auth(AuthMessage::SignInFailed(err.to_string())),
                        }
                    }),
                ),
                AuthMessage::SignedIn(user_profile) => {
                    let mut accounts = VecDeque::from(self.accounts.clone());
                    match user_profile.provider {
                        AuthProvider::Offline | AuthProvider::Custom { base_url: _ } => {
                            accounts.push_back(user_profile);
                        }
                        _ => {
                            accounts.push_front(user_profile);
                        }
                    }
                    self.accounts = accounts
                        .clone()
                        .into_iter()
                        .unique_by(|profile| profile.username.clone())
                        .collect();

                    if self.selected_account.is_some() {
                        Task::done(Message::SetDialog(None))
                    } else {
                        Task::done(Message::SetDialog(Some(Dialog::AccountSelection(
                            AccountSelectionDialog {
                                theme: self.theme.clone(),
                                accounts: self.accounts.clone(),
                                selected_account: None,
                            },
                        ))))
                    }
                }
                AuthMessage::SignInFailed(_) => Task::none(),
            },

            Message::Minecraft(minecraft_message) => match minecraft_message {
                MinecraftMessage::InstanceNameChanged(changed_name) => {
                    if let Some(ref mut dialog) = self.dialog
                        && let Dialog::Minecraft(minecraft_dialog) = dialog
                        && let MinecraftDialog::AddInstance {
                            theme: _,
                            name,
                            minecraft_version: _,
                        } = minecraft_dialog
                    {
                        *name = changed_name;
                    }
                    Task::none()
                }
                MinecraftMessage::QuitInstance(name) => {
                    if let Some(launched_instance) = self
                        .instances
                        .clone()
                        .into_iter()
                        .find(|instance| instance.0.name == name)
                    {
                        launched_instance.0.quit();
                    }
                    Task::none()
                }
                MinecraftMessage::ClearLogs(instance_name) => {
                    self.minecraft_console_output.remove_entry(&instance_name);
                    Task::none()
                }

                MinecraftMessage::AddInstance(name, _version) => {
                    let (sender, receiver) = std::sync::mpsc::channel::<Instance>();
                    tokio::spawn(async move {
                        let mut instance_data = Instance::default();
                        instance_data.name = name;
                        instance_data.game_dirs.set_file_name(&instance_data.name);
                        instance_data.runtime_dir.set_file_name(&instance_data.name);
                        instance_data.store().await.unwrap();
                        sender.send(instance_data).unwrap()
                    });
                    let instance = receiver.recv().unwrap();
                    self.instances.push((instance.clone(), false));
                    if let View::Dashboard(ref mut dashboard) = self.view {
                        dashboard.instances.push((instance, false))
                    }
                    Task::done(Message::SetDialog(None)).chain(Task::done(Message::Minecraft(
                        MinecraftMessage::SelectInstance(self.instances.len() - 1),
                    )))
                }
                MinecraftMessage::SelectInstance(index) => {
                    self.selected_instance = index;
                    Task::none()
                }
                MinecraftMessage::LaunchInstance(index) => {
                    if !self.accounts.is_empty()
                        && let View::Dashboard(ref mut dashboard) = self.view
                        && let Some(selected_account) = dashboard.selected_account.clone()
                    {
                        let ref mut instance = self.instances[index];
                        let ref mut launching = instance.1;

                        *launching = true;
                        let instance = instance.0.clone();
                        if self.minecraft_console_output.get(&instance.name).is_none() {
                            self.minecraft_console_output
                                .insert(instance.name.clone(), Vec::new());
                        }
                        Task::future(
                            crate::utils::minecraft::launch_minecraft(
                                instance.clone(),
                                self.accounts[selected_account].clone(),
                                self.minecraft_event_bus.clone(),
                                self.conf.security_checks,
                            )
                            .map(|launch_result| match launch_result {
                                Ok(_) => Message::Never,
                                Err(err) => Message::Minecraft(MinecraftMessage::LaunchFailed(
                                    err.to_string(),
                                )),
                            }),
                        )
                    } else {
                        Task::none()
                    }
                }
                _ => Task::none(),
            },

            _ => Task::none(),
        }
    }
}

fn load_refresh_token() -> Option<SecretString> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).ok()?;
    let token = entry.get_password().ok()?;
    Some(SecretString::from(token))
}

fn save_refresh_token(token: &SecretString) -> Result<(), crate::error::Error> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT)?;
    entry.set_password(token.expose_secret())?;
    Ok(())
}

async fn authenticate_microsoft(event_bus: EventBus) -> Result<UserProfile, crate::error::Error> {
    let mut auth = MicrosoftAuth::new(AZURE_CLIENT_ID).with_keyring("olivelauncher");
    let profile = if let Some(refresh_token) = load_refresh_token() {
        auth.authenticate_with_refresh_token(&refresh_token, Some(&event_bus))
            .await?
    } else {
        auth.set_device_code_callback(|code, verification_url| {
            open::that_detached(verification_url).unwrap();
            let mut clipboard = arboard::Clipboard::new().unwrap();
            clipboard.set_text(code).unwrap();
        });
        let profile = auth.authenticate(Some(&event_bus)).await.unwrap();
        if let AuthProvider::Microsoft {
            refresh_token: Some(refresh_token),
            ..
        } = &profile.provider
        {
            save_refresh_token(refresh_token)?;
        } else {
            return Err(Error::Generic("didn't get refresh token".to_string()));
        }
        profile
    };

    Ok(profile)
}

async fn authenticate_offline(
    mut auth: OfflineAuth,
    event_bus: EventBus,
) -> Result<UserProfile, crate::error::Error> {
    let user_profile = auth.authenticate(Some(&event_bus)).await?;
    let offline_account = OfflineAccount {
        username: user_profile.username.clone(),
        uuid: user_profile.uuid.clone(),
    };
    let offline_accounts = if let Some(mut offline_accounts) = OfflineAccounts::get().ok() {
        offline_accounts.0.push(offline_account);
        OfflineAccounts(
            offline_accounts
                .0
                .into_iter()
                .unique_by(|offline_account| offline_account.username.clone())
                .collect(),
        )
    } else {
        OfflineAccounts(vec![offline_account])
    };
    offline_accounts.store()?;
    Ok(user_profile)
}

fn listen_for_launcher_events() -> impl Sipper<Never, LauncherEvent> {
    sipper(async move |mut output| {
        let (sender, mut receiver) = mpsc::channel(4096);
        loop {
            output
                .send(crate::app::LauncherEvent::Ready(sender.clone()))
                .await;
            let event_bus = receiver.select_next_some().await;
            let mut event_receiver = event_bus.subscribe();
            while let Ok(event) = event_receiver.next().await {
                output.send(LauncherEvent::EventReceived(event)).await;
            }
        }
    })
}
