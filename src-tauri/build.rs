use std::path::PathBuf;
use std::process::Command;

fn main() {
    link_libmpv();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-headerpad_max_install_names");
    }
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&["shell_props", "shell_event"]),
        ),
    )
    .expect("failed to run tauri-build");
}

fn link_libmpv() {
    println!("cargo:rerun-if-env-changed=MPV_LIB_DIR");
    if let Ok(dir) = std::env::var("MPV_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
        return;
    }
    if let Some(dir) = downloaded_libmpv() {
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{dir}");
        return;
    }
    let output = match Command::new("pkg-config").args(["--libs-only-L", "mpv"]).output() {
        Ok(output) if output.status.success() => output,
        Ok(output) => return warn_mpv_not_found(String::from_utf8_lossy(&output.stderr).trim()),
        Err(err) => return warn_mpv_not_found(&err.to_string()),
    };
    for dir in String::from_utf8_lossy(&output.stdout).split_whitespace() {
        if let Some(dir) = dir.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={dir}");
        }
    }
}

fn downloaded_libmpv() -> Option<String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").ok()?;
    let target = std::env::var("TARGET").ok()?;
    let dir = PathBuf::from(manifest_dir).join("libmpv").join(target);
    dir.join("libmpv.dylib").exists().then(|| dir.display().to_string())
}

fn warn_mpv_not_found(reason: &str) {
    println!("cargo:warning=pkg-config could not find mpv, so set MPV_LIB_DIR if linking fails: {reason}");
}
