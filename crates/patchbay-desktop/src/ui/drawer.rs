use crate::Message;
use cosmic::Element;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{
    Space, button, column, divider, layer_container, row, scrollable, text, text_input, toggler,
};
use patchbay_core::config::ProviderIndexEntry;
use patchbay_core::{AuthField, FieldKind};
use std::collections::HashMap;

pub fn view<'a>(
    entries: &'a [ProviderIndexEntry],
    configuring_id: Option<&'a str>,
    schema_fields: &'a [AuthField],
    draft_values: &'a HashMap<String, String>,
    feedback: Option<&'a str>,
) -> Element<'a, Message> {
    let mut root = column![
        text::caption("Disabled modules are skipped before Wasmtime compiles them. Settings are isolated in providers/<id>.toml."),
    ]
    .spacing(12)
    .width(Length::Fill);

    if let Some(msg) = feedback {
        root = root.push(text::body(msg));
    }

    let mut cards = column![].spacing(10).width(Length::Fill);

    for entry in entries {
        let id_toggle = entry.id.clone();
        let id_cfg = entry.id.clone();
        let is_editing = configuring_id == Some(entry.id.as_str());

        let mut header_row = row![
            column![
                text::body(&entry.display_name),
                text::caption(format!("providers/{}.toml", entry.id)),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        if entry.enabled {
            let btn_label = if is_editing { "Close" } else { "Configure" };
            header_row = header_row
                .push(button::standard(btn_label).on_press(Message::OpenProviderConfig(id_cfg)));
        }

        header_row = header_row.push(
            toggler(entry.enabled)
                .on_toggle(move |val| Message::ToggleProvider(id_toggle.clone(), val)),
        );

        let mut card_col = column![header_row].spacing(10).width(Length::Fill);

        if is_editing {
            card_col = card_col.push(divider::horizontal::default());

            if schema_fields.is_empty() {
                card_col = card_col.push(text::caption("No fields declared in auth_schema()."));
            } else {
                for field in schema_fields {
                    let key = field.key.clone();
                    let val = draft_values
                        .get(&field.key)
                        .map(String::as_str)
                        .unwrap_or("");
                    let req = if field.required { " *" } else { "" };

                    let mut input = text_input(&field.label, val)
                        .on_input(move |v| Message::ProviderFieldChanged(key.clone(), v))
                        .width(Length::Fill);

                    if matches!(field.kind, FieldKind::Secret) {
                        input = input.password();
                    }

                    card_col = card_col.push(
                        column![text::caption(format!("{}{}", field.label, req)), input].spacing(4),
                    );
                }

                let save_id = entry.id.clone();
                card_col = card_col.push(
                    row![
                        Space::new().width(Length::Fill),
                        button::suggested("Save TOML")
                            .on_press(Message::SaveProviderConfig(save_id)),
                    ]
                    .width(Length::Fill),
                );
            }
        }

        cards = cards.push(
            layer_container(card_col)
                .layer(Layer::Secondary)
                .padding(12)
                .width(Length::Fill),
        );
    }

    root = root.push(scrollable(cards).height(Length::Fill));
    root.into()
}
