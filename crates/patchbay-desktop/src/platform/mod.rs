#[cfg(target_os = "macos")]
pub mod macos;

pub fn init_window_chrome() {
    #[cfg(target_os = "macos")]
    macos::apply_window_and_menu();
}
