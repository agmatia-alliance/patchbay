use crate::paths::resolve_paths;
use crate::terminal::TerminalMessage;
use crate::ui::{self, workbench::WorkspaceTab};
use cosmic::app::Task as AppTask;
use cosmic::cosmic_theme::Layer;
use cosmic::iced::{Alignment, Length, Subscription, window};
use cosmic::widget::{Space, column, divider, layer_container, row, text};
use cosmic::{Action, Application, Core, Element, Task};
use patchbay_core::config::{ConfigStore, ProviderIndexEntry};
use patchbay_core::{
    AuthField, Node, ProviderRuntime, RibbonAction, WasmProvider, WorkspaceSurface,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeFilter {
    All,
    Online,
    Offline,
}

pub struct PatchbayApp {
    pub core: Core,
    pub font_loaded: bool,
    pub config_store: Arc<ConfigStore>,
    pub config_dir: PathBuf,
    pub bundled_wasm_dir: PathBuf,
    pub user_wasm_dir: PathBuf,
    pub providers: Vec<Arc<WasmProvider>>,
    pub provider_names: Vec<String>,
    pub index_entries: Vec<ProviderIndexEntry>,
    pub active_provider: usize,
    pub search_query: String,
    pub filter: NodeFilter,
    pub nodes: Vec<Node>,
    pub selected_node: Option<Node>,
    pub actions: Vec<RibbonAction>,
    pub tabs: Vec<WorkspaceTab>,
    pub active_tab: Option<usize>,
    pub status_text: String,
    pub configuring_id: Option<String>,
    pub configuring_schema: Vec<AuthField>,
    pub configuring_draft: HashMap<String, String>,
    pub settings_feedback: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Message {
    FontLoaded,
    WindowOpened(window::Id),
    #[cfg(target_os = "macos")]
    PollNativeMenu,
    OpenSettings,
    OpenAbout,
    ReloadProviders,
    BootstrapDone(Result<(Vec<Arc<WasmProvider>>, Vec<ProviderIndexEntry>), String>),
    SelectProvider(usize),
    ToggleProvider(String, bool),
    OpenProviderConfig(String),
    SchemaLoaded(String, Result<Vec<AuthField>, String>),
    ProviderFieldChanged(String, String),
    SaveProviderConfig(String),
    SearchChanged(String),
    FilterChanged(NodeFilter),
    NodesLoaded(Result<Vec<Node>, String>),
    SelectNode(Node),
    ActionsLoaded(Result<Vec<RibbonAction>, String>),
    RunAction(String),
    SurfaceReady(String, Result<WorkspaceSurface, String>),
    ShowOverview,
    SelectTab(usize),
    CloseTab(usize),
    CloseActiveTab,
    Terminal(usize, TerminalMessage),
}

impl PatchbayApp {
    pub fn reload_providers_task(
        store: Arc<ConfigStore>,
        bundled: PathBuf,
        user: PathBuf,
    ) -> AppTask<Message> {
        Task::perform(
            async move {
                let runtime = ProviderRuntime::new().map_err(|e| e.to_string())?;
                runtime
                    .load_with_index(&[bundled.as_path(), user.as_path()], &store)
                    .await
                    .map_err(|e| e.to_string())
            },
            |res| Action::App(Message::BootstrapDone(res)),
        )
    }
}

impl Application for PatchbayApp {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.agmatia.patchbay";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, _flags: Self::Flags) -> (Self, AppTask<Self::Message>) {
        let paths = resolve_paths();
        let _ = std::fs::create_dir_all(&paths.user_wasm_dir);

        let config_store = Arc::new(
            ConfigStore::new(&paths.config_dir).expect("Failed to initialize config store"),
        );

        let font_task = cosmic::iced::font::load(Cow::Borrowed(lucide_icons::LUCIDE_FONT_BYTES))
            .map(|_| Action::App(Message::FontLoaded));

        let boot_task = Self::reload_providers_task(
            config_store.clone(),
            paths.bundled_wasm_dir.clone(),
            paths.user_wasm_dir.clone(),
        );

        #[allow(unused_mut)]
        let mut app = Self {
            core,
            font_loaded: false,
            config_store,
            config_dir: paths.config_dir,
            bundled_wasm_dir: paths.bundled_wasm_dir,
            user_wasm_dir: paths.user_wasm_dir,
            providers: Vec::new(),
            provider_names: Vec::new(),
            index_entries: Vec::new(),
            active_provider: 0,
            search_query: String::new(),
            filter: NodeFilter::All,
            nodes: Vec::new(),
            selected_node: None,
            actions: Vec::new(),
            tabs: Vec::new(),
            active_tab: None,
            status_text: "Initializing Wasmtime runtime...".into(),
            configuring_id: None,
            configuring_schema: Vec::new(),
            configuring_draft: HashMap::new(),
            settings_feedback: None,
        };

        #[cfg(target_os = "macos")]
        {
            app.core.window.show_close = false;
            app.core.window.show_maximize = false;
            app.core.window.show_minimize = false;
        }

        (app, Task::batch([font_task, boot_task]))
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        #[cfg(target_os = "macos")]
        {
            return Subscription::batch([
                window::open_events().map(Message::WindowOpened),
                cosmic::iced::time::every(std::time::Duration::from_millis(60))
                    .map(|_| Message::PollNativeMenu),
            ]);
        }

        #[cfg(not(target_os = "macos"))]
        {
            window::open_events().map(Message::WindowOpened)
        }
    }

    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        let mut items: Vec<Element<'_, Self::Message>> = Vec::new();

        #[cfg(target_os = "macos")]
        {
            items.push(Space::new().width(Length::Fixed(78.0)).into());
        }

        #[cfg(not(target_os = "macos"))]
        if self.font_loaded {
            items.push(crate::icons::lucide(lucide_icons::Icon::Server, 16.0).into());
        }

        items.push(text::title4("Patchbay").into());
        items
    }

    fn header_end(&self) -> Vec<Element<'_, Self::Message>> {
        Vec::new()
    }

    fn update(&mut self, message: Self::Message) -> AppTask<Self::Message> {
        crate::update::handle(self, message)
    }

    fn view(&self) -> Element<'_, Self::Message> {
        if !self.font_loaded {
            return Space::new().width(Length::Fill).height(Length::Fill).into();
        }

        let sidebar = ui::sidebar::view(
            &self.provider_names,
            self.active_provider,
            &self.nodes,
            self.selected_node.as_ref(),
            &self.search_query,
            self.filter,
        );

        let wb = ui::workbench::view(
            self.selected_node.as_ref(),
            &self.actions,
            &self.tabs,
            self.active_tab,
            &self.status_text,
            &self.config_dir,
            &self.bundled_wasm_dir,
            &self.user_wasm_dir,
            &self.index_entries,
            self.configuring_id.as_deref(),
            &self.configuring_schema,
            &self.configuring_draft,
            self.settings_feedback.as_deref(),
        );

        let main_split = row![sidebar, divider::vertical::default(), wb]
            .width(Length::Fill)
            .height(Length::Fill);

        let active_provider_name = self
            .provider_names
            .get(self.active_provider)
            .map(|s| s.as_str())
            .unwrap_or("No active provider");

        let status_bar = layer_container(
            row![
                text::caption(&self.status_text),
                Space::new().width(Length::Fill),
                text::caption(format!(
                    "{active_provider_name}  •  {} tab(s)",
                    self.tabs.len()
                )),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .layer(Layer::Primary)
        .padding([5, 14])
        .width(Length::Fill);

        let body = column![
            divider::horizontal::default(),
            main_split,
            divider::horizontal::default(),
            status_bar,
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        #[cfg(not(target_os = "macos"))]
        {
            use cosmic::widget::button;

            let mut menu_items = row![
                button::text("Settings").on_press(Message::OpenSettings),
                button::text("Reload").on_press(Message::ReloadProviders),
                button::text("About").on_press(Message::OpenAbout),
            ]
            .spacing(4)
            .align_y(Alignment::Center);

            if self.active_tab.is_some() {
                menu_items = menu_items.push(button::text("Home").on_press(Message::ShowOverview));
                menu_items =
                    menu_items.push(button::text("Close Tab").on_press(Message::CloseActiveTab));
            }

            let menu_bar = layer_container(
                row![menu_items, Space::new().width(Length::Fill)].align_y(Alignment::Center),
            )
            .layer(Layer::Primary)
            .padding([2, 8])
            .width(Length::Fill);

            return column![menu_bar, body]
                .width(Length::Fill)
                .height(Length::Fill)
                .into();
        }

        #[cfg(target_os = "macos")]
        {
            body.into()
        }
    }
}
