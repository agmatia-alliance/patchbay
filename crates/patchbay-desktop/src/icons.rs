use cosmic::iced::Font;
use cosmic::widget::{Text, text};
use lucide_icons::Icon;

pub const LUCIDE_FONT: Font = Font::with_name("lucide");

pub fn lucide<'a>(icon: Icon, size: f32) -> Text<'a, cosmic::Theme> {
    text(icon.to_string()).font(LUCIDE_FONT).size(size)
}
