pub mod config;
pub mod provider;
pub mod runtime;

use anyhow::Result;
use wasmtime::component::bindgen;

bindgen!({
    path: "../../wit/patchbay.wit",
    world: "provider",
    imports: { default: async },
    exports: { default: async },
});

pub use agmatia::patchbay::types::FieldKind;
pub use config::{AppConfig, ConfigStore, ProviderIndex, ProviderIndexEntry, ProviderSettings};
pub use provider::WasmProvider;
pub use runtime::ProviderRuntime;

pub(crate) trait IntoAnyhow<T> {
    fn into_anyhow(self) -> Result<T>;
}

impl<T> IntoAnyhow<T> for wasmtime::Result<T> {
    fn into_anyhow(self) -> Result<T> {
        self.map_err(|e| anyhow::anyhow!("{e:#}"))
    }
}
