use crate::app::{Message, NodeFilter};
use crate::icons::lucide;
use cosmic::Element;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Color, Length};
use cosmic::widget::{
    Space, button, column, container, divider, dropdown, layer_container, mouse_area, row,
    scrollable, text, text_input,
};
use lucide_icons::Icon;
use patchbay_core::Node;

pub fn view<'a>(
    provider_names: &'a [String],
    active_provider: usize,
    nodes: &'a [Node],
    selected_node: Option<&'a Node>,
    search_query: &'a str,
    filter: NodeFilter,
) -> Element<'a, Message> {
    let online_count = nodes.iter().filter(|n| n.online).count();

    let settings_btn = button::custom(lucide(Icon::Settings, 16.0))
        .class(cosmic::theme::Button::Text)
        .on_press(Message::OpenSettings)
        .padding([6, 8]);

    let provider_selector: Element<'a, Message> = if provider_names.is_empty() {
        row![lucide(Icon::Plug, 15.0), text::title4("Providers"),]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill)
            .into()
    } else {
        dropdown(
            provider_names,
            Some(active_provider),
            Message::SelectProvider,
        )
        .width(Length::Fill)
        .into()
    };

    let mut header = row![provider_selector]
        .spacing(6)
        .align_y(Alignment::Center)
        .width(Length::Fill);
    if !provider_names.is_empty() {
        header = header.push(text::caption(format!("{online_count}/{}", nodes.len())));
    }
    header = header.push(settings_btn);

    if provider_names.is_empty() {
        let empty_card = layer_container(
            column![
                container(
                    layer_container(lucide(Icon::Plug, 20.0))
                        .layer(Layer::Secondary)
                        .padding(10),
                )
                .center_x(Length::Fill),
                text::body("No Active Providers"),
                text::caption(
                    "Enable a Wasm provider module in Settings to inspect your infrastructure."
                ),
                Space::new().height(Length::Fixed(4.0)),
                button::suggested("Open Settings").on_press(Message::OpenSettings),
            ]
            .spacing(8)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        )
        .layer(Layer::Background)
        .padding(16)
        .width(Length::Fill);

        let content = column![header, divider::horizontal::default(), empty_card]
            .spacing(12)
            .width(Length::Fill)
            .height(Length::Fill);

        return layer_container(content)
            .layer(Layer::Primary)
            .padding(12)
            .width(Length::Fixed(264.0))
            .height(Length::Fill)
            .into();
    }

    let search_input = text_input("Filter nodes...", search_query)
        .on_input(Message::SearchChanged)
        .width(Length::Fill);

    let filter_btn = |label: &'a str, target: NodeFilter| -> Element<'a, Message> {
        let btn = if filter == target {
            button::suggested(label).on_press(Message::FilterChanged(target))
        } else {
            button::standard(label).on_press(Message::FilterChanged(target))
        };
        btn.width(Length::FillPortion(1)).into()
    };

    let filter_row = row![
        filter_btn("All", NodeFilter::All),
        filter_btn("Online", NodeFilter::Online),
        filter_btn("Offline", NodeFilter::Offline),
    ]
    .spacing(4)
    .width(Length::Fill);

    let query = search_query.trim().to_lowercase();
    let filtered_nodes: Vec<&Node> = nodes
        .iter()
        .filter(|n| match filter {
            NodeFilter::All => true,
            NodeFilter::Online => n.online,
            NodeFilter::Offline => !n.online,
        })
        .filter(|n| {
            query.is_empty()
                || n.label.to_lowercase().contains(&query)
                || n.id.to_lowercase().contains(&query)
        })
        .collect();

    let list_body: Element<'a, Message> = if filtered_nodes.is_empty() {
        let empty_msg = if nodes.is_empty() {
            "No nodes available"
        } else {
            "No matching nodes"
        };
        container(text::caption(empty_msg))
            .center_x(Length::Fill)
            .padding([24, 8])
            .width(Length::Fill)
            .into()
    } else {
        let mut items = column![].spacing(6).width(Length::Fill);

        for node in filtered_nodes {
            let is_selected = selected_node.map(|s| s.id == node.id).unwrap_or(false);

            let dot_color = if node.online {
                Color::from_rgb8(74, 222, 128)
            } else {
                Color::from_rgb8(113, 113, 122)
            };

            let status_label = if node.online { "ONLINE" } else { "OFFLINE" };

            let top_line = row![
                text("●").size(10).class(dot_color),
                text::body(&node.label),
                Space::new().width(Length::Fill),
                text::caption(status_label),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
            .width(Length::Fill);

            let card = layer_container(
                column![top_line, text::caption(&node.id)]
                    .spacing(4)
                    .width(Length::Fill),
            )
            .layer(if is_selected {
                Layer::Secondary
            } else {
                Layer::Background
            })
            .padding([8, 10])
            .width(Length::Fill);

            items = items.push(mouse_area(card).on_press(Message::SelectNode(node.clone())));
        }

        scrollable(items)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    let content = column![
        header,
        search_input,
        filter_row,
        divider::horizontal::default(),
        list_body,
    ]
    .spacing(10)
    .width(Length::Fill)
    .height(Length::Fill);

    layer_container(content)
        .layer(Layer::Primary)
        .padding(12)
        .width(Length::Fixed(264.0))
        .height(Length::Fill)
        .into()
}
