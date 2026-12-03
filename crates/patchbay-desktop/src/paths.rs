use std::path::{Path, PathBuf};

pub struct AppPaths {
    pub config_dir: PathBuf,
    pub bundled_wasm_dir: PathBuf,
    pub user_wasm_dir: PathBuf,
}

fn has_wasm_files(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("wasm"))
}

pub fn resolve_paths() -> AppPaths {
    let config_dir = {
        #[cfg(target_os = "macos")]
        {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|h| h.join("Library/Application Support/org.agmatia.patchbay"))
                .unwrap_or_else(|| PathBuf::from(".patchbay-dev"))
        }
        #[cfg(target_os = "windows")]
        {
            std::env::var_os("APPDATA")
                .map(PathBuf::from)
                .map(|a| a.join("Agmatia").join("Patchbay"))
                .unwrap_or_else(|| PathBuf::from(".patchbay-dev"))
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
                .map(|c| c.join("patchbay"))
                .unwrap_or_else(|| PathBuf::from(".patchbay-dev"))
        }
    };

    let user_wasm_dir = config_dir.join("plugins");

    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            candidates.push(exe_dir.join("../Resources"));
            candidates.push(exe_dir.join("../share/patchbay"));
            candidates.push(exe_dir.to_path_buf());
        }
    }

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    candidates.push(manifest_dir.join("../../providers/target/wasm32-wasip2/release"));
    candidates.push(manifest_dir.join("../../providers/target/wasm32-wasip2/debug"));

    let bundled_wasm_dir = candidates
        .into_iter()
        .find(|p| has_wasm_files(p))
        .unwrap_or_else(|| manifest_dir.join("../../providers/target/wasm32-wasip2/release"));

    AppPaths {
        config_dir,
        bundled_wasm_dir,
        user_wasm_dir,
    }
}
