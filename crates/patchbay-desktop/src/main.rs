mod app;
mod icons;
mod paths;
mod platform;
mod terminal;
mod ui;
mod update;

pub use app::{Message, NodeFilter, PatchbayApp};

use cosmic::iced::Size;

pub fn main() -> cosmic::iced::Result {
    #[allow(unused_mut)]
    let mut settings = cosmic::app::Settings::default().size(Size::new(1240.0, 780.0));

    #[cfg(target_os = "macos")]
    {
        settings = settings.client_decorations(false);
    }

    cosmic::app::run::<PatchbayApp>(settings, ())
}
