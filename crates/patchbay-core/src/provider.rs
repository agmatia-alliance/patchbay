use crate::agmatia::patchbay::{self, host_capabilities};
use crate::{AuthField, IntoAnyhow, Node, Provider, RibbonAction, WorkspaceSurface};
use anyhow::Result;
use std::fmt;
use std::path::Path;
use tokio::sync::Mutex;
use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Engine, Store};
use wasmtime_wasi::p2::add_to_linker_async;
use wasmtime_wasi::{ResourceTable, WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

pub(crate) struct HostState {
    wasi: WasiCtx,
    table: ResourceTable,
    provider_tag: String,
}

impl WasiView for HostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl patchbay::types::Host for HostState {}

impl host_capabilities::Host for HostState {
    async fn log(&mut self, msg: String) {
        println!("[{}] {}", self.provider_tag, msg);
    }

    async fn http_get(
        &mut self,
        url: String,
        _headers: Vec<(String, String)>,
    ) -> Result<String, String> {
        Err(format!("HTTP client is not wired yet (URL: {url})"))
    }
}

pub struct WasmProvider {
    pub id: String,
    pub name: String,
    store: Mutex<Store<HostState>>,
    instance: Provider,
}

impl fmt::Debug for WasmProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WasmProvider")
            .field("id", &self.id)
            .field("name", &self.name)
            .finish()
    }
}

impl WasmProvider {
    pub async fn from_file(engine: &Engine, wasm_path: &Path) -> Result<Self> {
        let component = Component::from_file(engine, wasm_path)
            .map_err(|e| anyhow::anyhow!("Failed to load component {:?}: {e:#}", wasm_path))?;

        let mut linker = Linker::new(engine);
        add_to_linker_async(&mut linker).into_anyhow()?;
        Provider::add_to_linker::<_, HasSelf<_>>(&mut linker, |state| state).into_anyhow()?;

        let id = wasm_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();

        let state = HostState {
            wasi: WasiCtxBuilder::new().inherit_stdio().build(),
            table: ResourceTable::new(),
            provider_tag: id.clone(),
        };

        let mut store = Store::new(engine, state);
        let instance = Provider::instantiate_async(&mut store, &component, &linker)
            .await
            .into_anyhow()?;

        let name = instance.call_provider_name(&mut store).await.into_anyhow()?;

        Ok(Self {
            id,
            name,
            store: Mutex::new(store),
            instance,
        })
    }

    pub async fn auth_schema(&self) -> Result<Vec<AuthField>> {
        let mut store = self.store.lock().await;
        self.instance
            .call_auth_schema(&mut *store)
            .await
            .into_anyhow()
    }

    pub async fn list_nodes(&self) -> Result<Vec<Node>> {
        let mut store = self.store.lock().await;
        let res = self.instance.call_list_nodes(&mut *store).await.into_anyhow()?;
        res.map_err(|e| anyhow::anyhow!(e))
    }

    pub async fn context_actions(&self, node: &Node) -> Result<Vec<RibbonAction>> {
        let mut store = self.store.lock().await;
        self.instance
            .call_context_actions(&mut *store, node)
            .await
            .into_anyhow()
    }

    pub async fn execute_action(
        &self,
        node_id: &str,
        action_id: &str,
    ) -> Result<WorkspaceSurface> {
        let mut store = self.store.lock().await;
        let res = self
            .instance
            .call_execute_action(&mut *store, node_id, action_id)
            .await
            .into_anyhow()?;
        res.map_err(|e| anyhow::anyhow!(e))
    }
}
