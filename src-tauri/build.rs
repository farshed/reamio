use std::path::{Path, PathBuf};
use std::process::Command;

const WINDOWS_LIBMPV_DLL: &str = "libmpv-2.dll";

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
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        return link_downloaded_libmpv();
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

fn link_downloaded_libmpv() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let dir = manifest_dir.join("libmpv");
    let ffmpeg_dir = manifest_dir.join("ffmpeg");
    println!("cargo:rerun-if-changed={}", dir.display());
    println!("cargo:rerun-if-changed={}", ffmpeg_dir.display());
    if !dir.join("mpv.lib").exists() {
        println!("cargo:warning=libmpv is missing from {}, so run `bun run sidecars`", dir.display());
        return;
    }
    println!("cargo:rustc-link-search=native={}", dir.display());
    copy_dll_next_to_exe(&dir.join(WINDOWS_LIBMPV_DLL));
    let ffmpeg_dlls = std::fs::read_dir(&ffmpeg_dir).into_iter().flatten().flatten().map(|entry| entry.path());
    for dll in ffmpeg_dlls.filter(|path| path.extension().is_some_and(|ext| ext == "dll")) {
        copy_dll_next_to_exe(&dll);
    }
}

fn copy_dll_next_to_exe(dll: &Path) {
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let (Some(profile_dir), Some(name)) = (out_dir.ancestors().nth(3), dll.file_name()) else {
        return;
    };
    let target = profile_dir.join(name);
    let size = |path: &Path| std::fs::metadata(path).map(|m| m.len()).ok();
    if size(&target) != size(dll) {
        if let Err(err) = std::fs::copy(dll, &target) {
            println!("cargo:warning=could not copy {} to {}: {err}", dll.display(), target.display());
        }
    }
}

fn warn_mpv_not_found(reason: &str) {
    println!("cargo:warning=pkg-config could not find mpv, so set MPV_LIB_DIR if linking fails: {reason}");
}
