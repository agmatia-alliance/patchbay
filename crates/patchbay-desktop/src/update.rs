use crate::app::{Message, PatchbayApp};
use crate::platform;
use crate::ui::workbench::{self, TabPayload, WorkspaceTab};
use cosmic::app::Task as AppTask;
use cosmic::{Action, Task};
use patchbay_core::config::ProviderSettings;

pub fn handle(app: &mut PatchbayApp, message: Message) -> AppTask<Message> {
    match message {
        Message::FontLoaded => {
            app.font_loaded = true;
            Task::none()
        }
        Message::WindowOpened(_) => {
            platform::init_window_chrome();
            Task::none()
        }
        #[cfg(target_os = "macos")]
        Message::PollNativeMenu => {
            let flags = platform::macos::take_menu_flags();
            if flags == 0 {
                return Task::none();
            }
            let mut tasks = Vec::new();
            if (flags & platform::macos::CMD_OPEN_SETTINGS) != 0 {
                tasks.push(handle(app, Message::OpenSettings));
            }
            if (flags & platform::macos::CMD_RELOAD_PROVIDERS) != 0 {
                tasks.push(handle(app, Message::ReloadProviders));
            }
            if (flags & platform::macos::CMD_SHOW_OVERVIEW) != 0 {
                tasks.push(handle(app, Message::ShowOverview));
            }
            if (flags & platform::macos::CMD_CLOSE_TAB) != 0 {
                tasks.push(handle(app, Message::CloseActiveTab));
            }
            if (flags & platform::macos::CMD_OPEN_ABOUT) != 0 {
                tasks.push(handle(app, Message::OpenAbout));
            }
            Task::batch(tasks)
        }
        Message::OpenSettings => {
            app.settings_feedback = None;
            if let Some(idx) = app
                .tabs
                .iter()
                .position(|t| matches!(t.payload, TabPayload::Settings))
            {
                app.active_tab = Some(idx);
            } else {
                app.tabs.push(WorkspaceTab {
                    title: "Settings".into(),
                    payload: TabPayload::Settings,
                });
                app.active_tab = Some(app.tabs.len() - 1);
            }
            Task::none()
        }
        Message::OpenAbout => {
            if let Some(idx) = app
                .tabs
                .iter()
                .position(|t| matches!(t.payload, TabPayload::About))
            {
                app.active_tab = Some(idx);
            } else {
                app.tabs.push(WorkspaceTab {
                    title: "About".into(),
                    payload: TabPayload::About,
                });
                app.active_tab = Some(app.tabs.len() - 1);
            }
            Task::none()
        }
        Message::ReloadProviders => PatchbayApp::reload_providers_task(
            app.config_store.clone(),
            app.bundled_wasm_dir.clone(),
            app.user_wasm_dir.clone(),
        ),
        Message::BootstrapDone(Ok((providers, entries))) => {
            platform::init_window_chrome();

            app.provider_names = providers.iter().map(|p| p.name.clone()).collect();
            app.providers = providers;
            app.index_entries = entries;

            if app.providers.is_empty() {
                app.nodes.clear();
                app.selected_node = None;
                app.status_text = "No providers enabled".into();
                return Task::none();
            }
            app.status_text = "Ready".into();
            handle(app, Message::SelectProvider(0))
        }
        Message::BootstrapDone(Err(e)) => {
            app.status_text = format!("Runtime error: {e}");
            Task::none()
        }
        Message::SelectProvider(idx) => {
            app.active_provider = idx;
            app.selected_node = None;
            app.actions.clear();

            let Some(provider) = app.providers.get(idx).cloned() else {
                return Task::none();
            };

            Task::perform(
                async move { provider.list_nodes().await.map_err(|e| e.to_string()) },
                |res| Action::App(Message::NodesLoaded(res)),
            )
        }
        Message::ToggleProvider(id, enabled) => {
            if app.configuring_id.as_deref() == Some(id.as_str()) && !enabled {
                app.configuring_id = None;
            }
            if let Some(entry) = app.index_entries.iter_mut().find(|e| e.id == id) {
                entry.enabled = enabled;
            }
            if let Ok(mut idx) = app.config_store.load_index() {
                idx.providers = app.index_entries.clone();
                let _ = app.config_store.save_index(&idx);
            }

            PatchbayApp::reload_providers_task(
                app.config_store.clone(),
                app.bundled_wasm_dir.clone(),
                app.user_wasm_dir.clone(),
            )
        }
        Message::OpenProviderConfig(id) => {
            if app.configuring_id.as_deref() == Some(id.as_str()) {
                app.configuring_id = None;
                return Task::none();
            }

            let Some(provider) = app.providers.iter().find(|p| p.id == id).cloned() else {
                return Task::none();
            };

            let saved = app
                .config_store
                .load_provider_settings(&id)
                .unwrap_or_default();
            app.configuring_id = Some(id.clone());
            app.configuring_draft = saved.values;
            app.configuring_schema.clear();
            app.settings_feedback = None;

            Task::perform(
                async move {
                    let res = provider.auth_schema().await.map_err(|e| e.to_string());
                    (id, res)
                },
                |(id, res)| Action::App(Message::SchemaLoaded(id, res)),
            )
        }
        Message::SchemaLoaded(id, Ok(fields)) => {
            if app.configuring_id.as_deref() == Some(id.as_str()) {
                app.configuring_schema = fields;
            }
            Task::none()
        }
        Message::SchemaLoaded(_, Err(e)) => {
            app.settings_feedback = Some(format!("Schema error: {e}"));
            Task::none()
        }
        Message::ProviderFieldChanged(key, value) => {
            app.configuring_draft.insert(key, value);
            Task::none()
        }
        Message::SaveProviderConfig(id) => {
            let settings = ProviderSettings {
                values: app.configuring_draft.clone(),
            };
            match app.config_store.save_provider_settings(&id, &settings) {
                Ok(()) => {
                    app.settings_feedback = Some(format!("Saved configuration for {id}"));
                }
                Err(e) => {
                    app.settings_feedback = Some(format!("Save error: {e}"));
                }
            }
            Task::none()
        }
        Message::SearchChanged(val) => {
            app.search_query = val;
            Task::none()
        }
        Message::FilterChanged(f) => {
            app.filter = f;
            Task::none()
        }
        Message::NodesLoaded(Ok(nodes)) => {
            app.nodes = nodes;
            Task::none()
        }
        Message::NodesLoaded(Err(e)) => {
            app.status_text = format!("Failed to list nodes: {e}");
            Task::none()
        }
        Message::SelectNode(node) => {
            app.selected_node = Some(node.clone());
            app.active_tab = None;

            let Some(provider) = app.providers.get(app.active_provider).cloned() else {
                return Task::none();
            };

            Task::perform(
                async move {
                    provider
                        .context_actions(&node)
                        .await
                        .map_err(|e| e.to_string())
                },
                |res| Action::App(Message::ActionsLoaded(res)),
            )
        }
        Message::ActionsLoaded(Ok(actions)) => {
            app.actions = actions;
            Task::none()
        }
        Message::ActionsLoaded(Err(e)) => {
            app.status_text = format!("Actions error: {e}");
            Task::none()
        }
        Message::RunAction(action_id) => {
            let (Some(provider), Some(node)) = (
                app.providers.get(app.active_provider).cloned(),
                app.selected_node.clone(),
            ) else {
                return Task::none();
            };

            let tab_title = format!("{} • {}", node.label, action_id);
            Task::perform(
                async move {
                    let res = provider
                        .execute_action(&node.id, &action_id)
                        .await
                        .map_err(|e| e.to_string());
                    (tab_title, res)
                },
                |(title, res)| Action::App(Message::SurfaceReady(title, res)),
            )
        }
        Message::SurfaceReady(title, Ok(surface)) => {
            app.tabs.push(WorkspaceTab {
                title,
                payload: workbench::surface_to_payload(surface),
            });
            app.active_tab = Some(app.tabs.len() - 1);
            Task::none()
        }
        Message::SurfaceReady(_, Err(e)) => {
            app.status_text = format!("Execution error: {e}");
            Task::none()
        }
        Message::ShowOverview => {
            app.active_tab = None;
            Task::none()
        }
        Message::SelectTab(idx) => {
            if idx < app.tabs.len() {
                app.active_tab = Some(idx);
            }
            Task::none()
        }
        Message::CloseTab(idx) => {
            if idx < app.tabs.len() {
                app.tabs.remove(idx);
                app.active_tab = if app.tabs.is_empty() {
                    None
                } else {
                    Some(idx.saturating_sub(1))
                };
            }
            Task::none()
        }
        Message::CloseActiveTab => {
            if let Some(idx) = app.active_tab {
                return handle(app, Message::CloseTab(idx));
            }
            Task::none()
        }
        Message::Terminal(tab_idx, term_msg) => {
            if let Some(tab) = app.tabs.get_mut(tab_idx) {
                if let TabPayload::Terminal(session) = &mut tab.payload {
                    session.update(term_msg);
                }
            }
            Task::none()
        }
    }
}
