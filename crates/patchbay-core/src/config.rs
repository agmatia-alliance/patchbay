use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_provider_id: Option<String>,
    pub font_size: u16,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_provider_id: None,
            font_size: 13,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderIndexEntry {
    pub id: String,
    pub display_name: String,
    pub file_name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderIndex {
    #[serde(default)]
    pub providers: Vec<ProviderIndexEntry>,
}

/// Ізольований конфіг конкретного провайдера (зберігається у providers/<id>.toml)
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderSettings {
    #[serde(default)]
    pub values: HashMap<String, String>,
}

pub struct ConfigStore {
    root_dir: PathBuf,
}

impl ConfigStore {
    pub fn new(root_dir: impl Into<PathBuf>) -> Result<Self> {
        let root_dir = root_dir.into();
        fs::create_dir_all(root_dir.join("providers"))
            .context("Failed to create config directories")?;
        Ok(Self { root_dir })
    }

    pub fn load_app_config(&self) -> Result<AppConfig> {
        let path = self.root_dir.join("config.toml");
        if !path.exists() {
            let cfg = AppConfig::default();
            self.save_app_config(&cfg)?;
            return Ok(cfg);
        }
        let raw = fs::read_to_string(&path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_app_config(&self, cfg: &AppConfig) -> Result<()> {
        let path = self.root_dir.join("config.toml");
        fs::write(path, toml::to_string_pretty(cfg)?)?;
        Ok(())
    }

    pub fn load_index(&self) -> Result<ProviderIndex> {
        let path = self.root_dir.join("providers.index.toml");
        if !path.exists() {
            return Ok(ProviderIndex::default());
        }
        let raw = fs::read_to_string(&path)?;
        Ok(toml::from_str(&raw)?)
    }

    pub fn save_index(&self, index: &ProviderIndex) -> Result<()> {
        let path = self.root_dir.join("providers.index.toml");
        fs::write(path, toml::to_string_pretty(index)?)?;
        Ok(())
    }

    /// Читає ізольований конфіг конкретного провайдера
    pub fn load_provider_settings(&self, provider_id: &str) -> Result<ProviderSettings> {
        let path = self.provider_config_path(provider_id);
        if !path.exists() {
            return Ok(ProviderSettings::default());
        }
        let raw = fs::read_to_string(&path)?;
        Ok(toml::from_str(&raw)?)
    }

    /// Зберігає конфіг у providers/<provider_id>.toml
    pub fn save_provider_settings(
        &self,
        provider_id: &str,
        settings: &ProviderSettings,
    ) -> Result<()> {
        let path = self.provider_config_path(provider_id);
        fs::write(path, toml::to_string_pretty(settings)?)?;
        Ok(())
    }

    /// Повністю очищає сліди провайдера з конфігів та індексу
    pub fn purge_provider(&self, provider_id: &str) -> Result<()> {
        let path = self.provider_config_path(provider_id);
        if path.exists() {
            fs::remove_file(path)?;
        }
        let mut index = self.load_index()?;
        index.providers.retain(|p| p.id != provider_id);
        self.save_index(&index)?;
        Ok(())
    }

    fn provider_config_path(&self, provider_id: &str) -> PathBuf {
        self.root_dir
            .join("providers")
            .join(format!("{provider_id}.toml"))
    }
}
