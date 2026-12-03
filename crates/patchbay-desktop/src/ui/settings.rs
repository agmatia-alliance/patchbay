use crate::app::Message;
use crate::icons::lucide;
use crate::ui::workbench::clean_path;
use cosmic::Element;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{
    Space, button, column, container, divider, layer_container, row, scrollable, text, text_input,
    toggler,
};
use lucide_icons::Icon;
use patchbay_core::AuthField;
use patchbay_core::config::ProviderIndexEntry;
use std::collections::HashMap;
use std::path::Path;

pub fn view<'a>(
    entries: &'a [ProviderIndexEntry],
    configuring_id: Option<&'a str>,
    configuring_schema: &'a [AuthField],
    configuring_draft: &'a HashMap<String, String>,
    feedback: Option<&'a str>,
    config_dir: &'a Path,
    bundled_dir: &'a Path,
    user_dir: &'a Path,
) -> Element<'a, Message> {
    let header = row![
        lucide(Icon::Settings, 22.0),
        column![
            text::title2("Settings"),
            text::caption("Manage runtime preferences, provider plugins, and credentials"),
        ]
        .spacing(2),
        Space::new().width(Length::Fill),
        button::standard("Reload Plugins").on_press(Message::ReloadProviders),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let mut providers_col = column![
        row![
            lucide(Icon::Plug, 16.0),
            text::title4("Providers & Authentication"),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        text::caption(
            "Enable Wasm provider modules and configure their isolated credentials. Disabled modules are not loaded into Wasmtime.",
        ),
        divider::horizontal::default(),
    ]
    .spacing(10)
    .width(Length::Fill);

    if let Some(msg) = feedback {
        providers_col = providers_col.push(
            layer_container(text::caption(msg))
                .layer(Layer::Secondary)
                .padding([8, 12])
                .width(Length::Fill),
        );
    }

    if entries.is_empty() {
        providers_col = providers_col.push(
            layer_container(
                column![
                    text::body("No provider plugins detected"),
                    text::caption(format!(
                        "Place compiled .wasm modules into {} and click Reload Plugins.",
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
            let id_toggle = entry.id.clone();
            let id_cfg = entry.id.clone();
            let is_configuring = configuring_id == Some(entry.id.as_str());

            let mut row_controls = row![
                column![
                    text::body(&entry.display_name),
                    text::caption(format!("id: {}  •  {}", entry.id, entry.file_name)),
                ]
                .spacing(2),
                Space::new().width(Length::Fill),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Length::Fill);

            if entry.enabled {
                let cfg_label = if is_configuring {
                    "Close Form"
                } else {
                    "Configure"
                };
                row_controls = row_controls.push(
                    button::standard(cfg_label).on_press(Message::OpenProviderConfig(id_cfg)),
                );
            }

            row_controls = row_controls.push(
                toggler(entry.enabled)
                    .on_toggle(move |val| Message::ToggleProvider(id_toggle.clone(), val)),
            );

            let mut item_col = column![row_controls].spacing(10).width(Length::Fill);

            if is_configuring {
                item_col = item_col.push(divider::horizontal::default());

                if configuring_schema.is_empty() {
                    item_col = item_col.push(text::caption(
                        "This provider requires no authentication fields.",
                    ));
                } else {
                    for field in configuring_schema {
                        let val = configuring_draft
                            .get(&field.key)
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        let key = field.key.clone();

                        let mut input = text_input(&field.label, val)
                            .on_input(move |v| Message::ProviderFieldChanged(key.clone(), v))
                            .width(Length::Fill);

                        let kind_dbg = format!("{:?}", field.kind).to_lowercase();
                        if kind_dbg.contains("secret") || kind_dbg.contains("password") {
                            input = input.password();
                        }

                        item_col = item_col.push(
                            column![text::caption(&field.label), input]
                                .spacing(4)
                                .width(Length::Fill),
                        );
                    }

                    let save_id = entry.id.clone();
                    item_col = item_col.push(
                        row![
                            Space::new().width(Length::Fill),
                            button::suggested("Save Credentials")
                                .on_press(Message::SaveProviderConfig(save_id)),
                        ]
                        .width(Length::Fill),
                    );
                }
            }

            let card = layer_container(item_col)
                .layer(Layer::Background)
                .padding([12, 16])
                .width(Length::Fill);

            providers_col = providers_col.push(card);
        }
    }

    let providers_section = layer_container(providers_col)
        .layer(Layer::Primary)
        .padding(20)
        .width(Length::Fill);

    let path_row = |label: &'a str, path: &'a Path| -> Element<'a, Message> {
        row![
            text::body(label).width(Length::Fixed(180.0)),
            text::caption(clean_path(path)),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    };

    let paths_section = layer_container(
        column![
            row![
                lucide(Icon::Folder, 16.0),
                text::title4("Storage & Plugin Paths"),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            divider::horizontal::default(),
            path_row("Configuration", config_dir),
            path_row("User Plugins", user_dir),
            path_row("Bundled Plugins", bundled_dir),
        ]
        .spacing(10)
        .width(Length::Fill),
    )
    .layer(Layer::Primary)
    .padding(20)
    .width(Length::Fill);

    scrollable(
        container(
            column![header, providers_section, paths_section]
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
