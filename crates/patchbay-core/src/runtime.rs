use crate::config::{ConfigStore, ProviderIndexEntry};
use crate::{IntoAnyhow, WasmProvider};
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use wasmtime::{Config, Engine};

pub struct ProviderRuntime {
    engine: Engine,
}

impl ProviderRuntime {
    pub fn new() -> Result<Self> {
        let mut config = Config::new();
        config.wasm_component_model(true);

        let engine = Engine::new(&config).into_anyhow()?;
        Ok(Self { engine })
    }

    pub async fn load_with_index(
        &self,
        wasm_dirs: &[&Path],
        store: &ConfigStore,
    ) -> Result<(Vec<Arc<WasmProvider>>, Vec<ProviderIndexEntry>)> {
        let mut index = store.load_index()?;
        let mut active_providers = Vec::new();
        let mut index_dirty = false;

        for wasm_dir in wasm_dirs {
            if !wasm_dir.exists() {
                continue;
            }

            for entry in std::fs::read_dir(wasm_dir)? {
                let path = entry?.path();
                if path.extension().and_then(|e| e.to_str()) != Some("wasm") {
                    continue;
                }

                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                let id = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string();

                if let Some(existing) = index.providers.iter().find(|p| p.id == id) {
                    if !existing.enabled {
                        continue;
                    }
                    if let Ok(provider) = WasmProvider::from_file(&self.engine, &path).await {
                        active_providers.push(Arc::new(provider));
                    }
                } else if let Ok(provider) = WasmProvider::from_file(&self.engine, &path).await {
                    index.providers.push(ProviderIndexEntry {
                        id,
                        display_name: provider.name.clone(),
                        file_name,
                        enabled: true,
                    });
                    active_providers.push(Arc::new(provider));
                    index_dirty = true;
                }
            }
        }

        if index_dirty {
            store.save_index(&index)?;
        }

        Ok((active_providers, index.providers))
    }
}
