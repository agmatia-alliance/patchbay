use crate::app::Message;
use crate::icons::lucide;
use crate::terminal::TerminalSession;
use cosmic::Element;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Color, Length};
use cosmic::widget::{
    Space, button, column, container, divider, layer_container, row, scrollable, text,
};
use lucide_icons::Icon;
use patchbay_core::config::ProviderIndexEntry;
use patchbay_core::{AuthField, Node, RibbonAction, WorkspaceSurface};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

pub struct WorkspaceTab {
    pub title: String,
    pub payload: TabPayload,
}

pub enum TabPayload {
    Terminal(TerminalSession),
    Message(String),
    Settings,
    About,
}

pub fn surface_to_payload(surface: WorkspaceSurface) -> TabPayload {
    match surface {
        WorkspaceSurface::Terminal(stream_id) => {
            TabPayload::Terminal(TerminalSession::new(stream_id))
        }
        other => TabPayload::Message(format!("{other:?}")),
    }
}

pub fn clean_path(path: &Path) -> String {
    if let Ok(canon) = std::fs::canonicalize(path) {
        return canon.to_string_lossy().into_owned();
    }
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out.to_string_lossy().into_owned()
}

fn square_badge<'a>(icon: Icon, icon_size: f32, box_size: f32) -> Element<'a, Message> {
    layer_container(
        container(lucide(icon, icon_size).class(Color::from_rgb8(56, 189, 248)))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .layer(Layer::Secondary)
    .width(Length::Fixed(box_size))
    .height(Length::Fixed(box_size))
    .into()
}

fn home_view<'a>(
    status_text: &'a str,
    entries: &'a [ProviderIndexEntry],
    user_dir: &'a Path,
) -> Element<'a, Message> {
    let enabled_count = entries.iter().filter(|e| e.enabled).count();

    let hero = layer_container(
        row![
            square_badge(Icon::Server, 26.0, 52.0),
            column![
                text::title2("Patchbay"),
                text::body(
                    "Modular infrastructure workbench for SSH, cloud targets, and isolated Wasm providers.",
                ),
                text::caption(format!(
                    "Status: {}  •  {} of {} provider(s) active",
                    status_text,
                    enabled_count,
                    entries.len()
                )),
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
            button::suggested("Settings").on_press(Message::OpenSettings),
        ]
        .spacing(16)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .layer(Layer::Primary)
    .padding(22)
    .width(Length::Fill);

    // Ліва колонка: знайдені Wasm-провайдери
    let mut providers_list = column![
        row![
            lucide(Icon::Plug, 16.0),
            text::title4("Installed Providers"),
            Space::new().width(Length::Fill),
            text::caption(format!("{} module(s)", entries.len())),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .width(Length::Fill),
        divider::horizontal::default(),
    ]
    .spacing(10)
    .width(Length::Fill);

    if entries.is_empty() {
        providers_list = providers_list.push(
            layer_container(
                column![
                    text::body("No provider modules found"),
                    text::caption(format!(
                        "Place compiled .wasm components into {} and click Reload.",
                        clean_path(user_dir)
                    )),
                ]
                .spacing(4),
            )
            .layer(Layer::Background)
            .padding(14)
            .width(Length::Fill),
        );
    } else {
        for entry in entries {
            let dot_color = if entry.enabled {
                Color::from_rgb8(74, 222, 128)
            } else {
                Color::from_rgb8(113, 113, 122)
            };
            let state_label = if entry.enabled { "Active" } else { "Disabled" };

            let item = layer_container(
                row![
                    text("●").size(10).class(dot_color),
                    column![
                        text::body(&entry.display_name),
                        text::caption(&entry.file_name),
                    ]
                    .spacing(2),
                    Space::new().width(Length::Fill),
                    text::caption(state_label).class(dot_color),
                    button::standard("Manage").on_press(Message::OpenSettings),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .layer(Layer::Background)
            .padding([10, 14])
            .width(Length::Fill);

            providers_list = providers_list.push(item);
        }
    }

    let left_col = layer_container(providers_list)
        .layer(Layer::Primary)
        .padding(20)
        .width(Length::FillPortion(3));

    // Права колонка: швидкі дії та рантайм
    let quick_row =
        |icon: Icon, title: &'a str, sub: &'a str, msg: Message| -> Element<'a, Message> {
            layer_container(
                row![
                    lucide(icon, 16.0).class(Color::from_rgb8(56, 189, 248)),
                    column![text::body(title), text::caption(sub)].spacing(2),
                    Space::new().width(Length::Fill),
                    button::standard("Open").on_press(msg),
                ]
                .spacing(10)
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .layer(Layer::Background)
            .padding([10, 14])
            .width(Length::Fill)
            .into()
        };

    let right_col = layer_container(
        column![
            row![
                lucide(Icon::Terminal, 16.0),
                text::title4("Workspace Actions"),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            divider::horizontal::default(),
            quick_row(
                Icon::Settings,
                "Configure Providers",
                "Toggle modules and manage credentials",
                Message::OpenSettings,
            ),
            quick_row(
                Icon::RefreshCw,
                "Rescan Plugin Directories",
                "Reload Wasm components from disk",
                Message::ReloadProviders,
            ),
            quick_row(
                Icon::Info,
                "About Patchbay",
                "Version, sandbox runtime, and paths",
                Message::OpenAbout,
            ),
        ]
        .spacing(10)
        .width(Length::Fill),
    )
    .layer(Layer::Primary)
    .padding(20)
    .width(Length::FillPortion(2));

    let grid = row![left_col, right_col]
        .spacing(16)
        .align_y(Alignment::Start)
        .width(Length::Fill);

    scrollable(
        container(
            column![hero, grid]
                .spacing(16)
                .padding(24)
                .max_width(1040.0)
                .width(Length::Fill),
        )
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn about_view<'a>(
    config_dir: &'a Path,
    bundled_dir: &'a Path,
    user_dir: &'a Path,
) -> Element<'a, Message> {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    let hero = layer_container(
        row![
            square_badge(Icon::Server, 28.0, 56.0),
            column![
                text::title2("Patchbay"),
                text::body(format!(
                    "Version {} ({})  •  {}-{}",
                    env!("CARGO_PKG_VERSION"),
                    profile,
                    std::env::consts::ARCH,
                    std::env::consts::OS,
                )),
                text::caption("Agmatia Alliance  •  agmatia.org"),
            ]
            .spacing(4),
            Space::new().width(Length::Fill),
        ]
        .spacing(16)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .layer(Layer::Primary)
    .padding(22)
    .width(Length::Fill);

    let info_row = |label: &'a str, value: String| -> Element<'a, Message> {
        row![
            text::body(label).width(Length::Fixed(180.0)),
            text::caption(value),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    };

    let runtime_card = layer_container(
        column![
            row![
                lucide(Icon::Info, 16.0),
                text::title4("Runtime & Architecture"),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            divider::horizontal::default(),
            info_row(
                "Plugin Sandbox",
                "Wasmtime Component Model (wasm32-wasip2)".into(),
            ),
            info_row("UI Toolkit", "libcosmic / Iced (COSMIC Dark)".into()),
            info_row("Iconography", "Lucide Icon Font".into()),
            info_row("Config Directory", clean_path(config_dir)),
            info_row("Bundled Plugins", clean_path(bundled_dir)),
            info_row("User Plugins", clean_path(user_dir)),
        ]
        .spacing(10)
        .width(Length::Fill),
    )
    .layer(Layer::Primary)
    .padding(22)
    .width(Length::Fill);

    scrollable(
        container(
            column![hero, runtime_card]
                .spacing(16)
                .padding(24)
                .max_width(860.0)
                .width(Length::Fill),
        )
        .center_x(Length::Fill)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    selected_node: Option<&'a Node>,
    actions: &'a [RibbonAction],
    tabs: &'a [WorkspaceTab],
    active_tab: Option<usize>,
    status_text: &'a str,
    config_dir: &'a Path,
    bundled_dir: &'a Path,
    user_dir: &'a Path,
    index_entries: &'a [ProviderIndexEntry],
    configuring_id: Option<&'a str>,
    configuring_schema: &'a [AuthField],
    configuring_draft: &'a HashMap<String, String>,
    settings_feedback: Option<&'a str>,
) -> Element<'a, Message> {
    let mut root = column![].width(Length::Fill).height(Length::Fill);

    if selected_node.is_some() || !tabs.is_empty() {
        let mut tab_strip = row![].spacing(6).align_y(Alignment::Center);

        let (root_icon, root_label) = if let Some(node) = selected_node {
            (Icon::Server, format!("Overview • {}", node.label))
        } else {
            (Icon::Server, "Home".to_string())
        };

        let root_active = active_tab.is_none();
        let root_btn = button::custom(
            row![lucide(root_icon, 14.0), text::body(root_label)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .class(cosmic::theme::Button::Text)
        .on_press(Message::ShowOverview)
        .padding([6, 10]);

        let root_tab = layer_container(root_btn)
            .layer(if root_active {
                Layer::Secondary
            } else {
                Layer::Background
            })
            .padding([0, 2]);
        tab_strip = tab_strip.push(root_tab);

        for (idx, tab) in tabs.iter().enumerate() {
            let is_active = active_tab == Some(idx);

            let tab_icon = match &tab.payload {
                TabPayload::Terminal(_) => Icon::Terminal,
                TabPayload::Settings => Icon::Settings,
                TabPayload::About => Icon::Info,
                TabPayload::Message(_) => Icon::Server,
            };

            let title_btn = button::custom(
                row![lucide(tab_icon, 14.0), text::body(&tab.title)]
                    .spacing(6)
                    .align_y(Alignment::Center),
            )
            .class(cosmic::theme::Button::Text)
            .on_press(Message::SelectTab(idx))
            .padding([6, 8]);

            let close_btn = button::custom(lucide(Icon::X, 13.0))
                .class(cosmic::theme::Button::Text)
                .on_press(Message::CloseTab(idx))
                .padding([6, 6]);

            let tab_item = layer_container(
                row![title_btn, close_btn]
                    .spacing(2)
                    .align_y(Alignment::Center),
            )
            .layer(if is_active {
                Layer::Secondary
            } else {
                Layer::Background
            })
            .padding([0, 4]);

            tab_strip = tab_strip.push(tab_item);
        }

        let bar = layer_container(
            row![tab_strip, Space::new().width(Length::Fill)]
                .align_y(Alignment::Center)
                .width(Length::Fill),
        )
        .layer(Layer::Primary)
        .padding([6, 12])
        .width(Length::Fill);

        root = root.push(bar);
        root = root.push(divider::horizontal::default());
    }

    if let Some(tab_idx) = active_tab {
        if let Some(tab) = tabs.get(tab_idx) {
            return match &tab.payload {
                TabPayload::Settings => root
                    .push(crate::ui::settings::view(
                        index_entries,
                        configuring_id,
                        configuring_schema,
                        configuring_draft,
                        settings_feedback,
                        config_dir,
                        bundled_dir,
                        user_dir,
                    ))
                    .into(),
                TabPayload::About => root
                    .push(about_view(config_dir, bundled_dir, user_dir))
                    .into(),
                TabPayload::Terminal(session) => root
                    .push(
                        container(
                            session
                                .view()
                                .map(move |msg| Message::Terminal(tab_idx, msg)),
                        )
                        .padding(10)
                        .width(Length::Fill)
                        .height(Length::Fill),
                    )
                    .into(),
                TabPayload::Message(msg) => root
                    .push(
                        container(
                            layer_container(
                                scrollable(text::body(msg))
                                    .width(Length::Fill)
                                    .height(Length::Fill),
                            )
                            .layer(Layer::Primary)
                            .padding(16)
                            .width(Length::Fill)
                            .height(Length::Fill),
                        )
                        .padding(10)
                        .width(Length::Fill)
                        .height(Length::Fill),
                    )
                    .into(),
            };
        }
    }

    if let Some(node) = selected_node {
        let dot_color = if node.online {
            Color::from_rgb8(74, 222, 128)
        } else {
            Color::from_rgb8(113, 113, 122)
        };
        let state_text = if node.online { "Online" } else { "Offline" };

        let header_card = layer_container(
            row![
                column![
                    row![
                        text("●").size(12).class(dot_color),
                        text::title3(&node.label),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    text::caption(format!("ID: {}", node.id)),
                ]
                .spacing(4),
                Space::new().width(Length::Fill),
                text::body(state_text).class(dot_color),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .layer(Layer::Primary)
        .padding([14, 18])
        .width(Length::Fill);

        let mut action_cards = column![text::title4("Available Sessions & Tools")].spacing(10);

        if actions.is_empty() {
            action_cards = action_cards.push(text::caption(
                "No actions exposed by provider for this node.",
            ));
        } else {
            for (idx, act) in actions.iter().enumerate() {
                let launch_btn = if idx == 0 {
                    button::suggested("Launch").on_press(Message::RunAction(act.id.clone()))
                } else {
                    button::standard("Launch").on_press(Message::RunAction(act.id.clone()))
                };

                let item = layer_container(
                    row![
                        column![text::body(&act.title), text::caption(&act.id)].spacing(2),
                        Space::new().width(Length::Fill),
                        launch_btn,
                    ]
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .layer(Layer::Primary)
                .padding([10, 14])
                .width(Length::Fill);

                action_cards = action_cards.push(item);
            }
        }

        return root
            .push(
                column![header_card, action_cards]
                    .spacing(16)
                    .padding(16)
                    .width(Length::Fill)
                    .height(Length::Fill),
            )
            .into();
    }

    root.push(home_view(status_text, index_entries, user_dir))
        .into()
}
