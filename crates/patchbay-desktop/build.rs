use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=../../wit/patchbay.wit");
    println!("cargo:rerun-if-changed=../providers");

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let manifest = Path::new("..").join("providers").join("Cargo.toml");

    let status = Command::new(cargo)
        .args([
            "build",
            "--manifest-path",
            manifest.to_str().unwrap(),
            "--target",
            "wasm32-wasip2",
            "--release",
        ])
        .status()
        .expect("Failed to invoke cargo for wasm providers");

    assert!(status.success(), "Failed to build wasm providers");
}
