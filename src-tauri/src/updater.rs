use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::tray;
use crate::window::MAIN_WINDOW;

static BUSY: AtomicBool = AtomicBool::new(false);
const SKIPPED_VERSION_FILE: &str = "skipped-update";
const UPDATE: &str = "Update";
const SKIP: &str = "Skip This Version";
const LATER: &str = "Later";

pub fn check_on_launch<R: Runtime>(app: &AppHandle<R>) {
    if cfg!(debug_assertions) {
        return;
    }
    spawn_check(app, false);
}

pub fn check_now<R: Runtime>(app: &AppHandle<R>) {
    spawn_check(app, true);
}

fn spawn_check<R: Runtime>(app: &AppHandle<R>, asked: bool) {
    if BUSY.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        match app.updater() {
            Ok(updater) => match updater.check().await {
                Ok(Some(update)) if asked || skipped_version(&app).as_deref() != Some(&update.version) => {
                    return offer(&app, update)
                }
                Ok(Some(update)) => log::info!("Reamio {} is available, but it was skipped", update.version),
                Ok(None) if asked => {
                    let version = &app.package_info().version;
                    message(&app, "No updates", &format!("Reamio {version} is the latest version.")).show(|_| {});
                }
                Ok(None) => {}
                Err(err) => report_check_error(&app, asked, &err),
            },
            Err(err) => report_check_error(&app, asked, &err),
        }
        BUSY.store(false, Ordering::SeqCst);
    });
}

fn report_check_error<R: Runtime>(app: &AppHandle<R>, asked: bool, err: &tauri_plugin_updater::Error) {
    log::warn!("could not check for updates: {err}");
    if asked {
        message(app, "Could not check for updates", &err.to_string())
            .kind(MessageDialogKind::Error)
            .show(|_| {});
    }
}

fn offer<R: Runtime>(app: &AppHandle<R>, update: Update) {
    let text = format!(
        "Reamio {} is available. You have {}.\n\nThe update downloads in the background and Reamio restarts when it is ready.",
        update.version, update.current_version
    );
    let app = app.clone();
    message(&app, "Update available", &text)
        .buttons(MessageDialogButtons::YesNoCancelCustom(UPDATE.into(), SKIP.into(), LATER.into()))
        .show_with_result(move |result| {
            let choice = match result {
                MessageDialogResult::Custom(label) => label,
                MessageDialogResult::Yes => UPDATE.into(),
                MessageDialogResult::No => SKIP.into(),
                _ => LATER.into(),
            };
            match choice.as_str() {
                UPDATE => drop(tauri::async_runtime::spawn(install(app, update))),
                SKIP => skip(&app, &update.version),
                _ => BUSY.store(false, Ordering::SeqCst),
            }
        });
}

fn skip<R: Runtime>(app: &AppHandle<R>, version: &str) {
    let saved = skipped_version_file(app).and_then(|path| {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        Ok(fs::write(path, version)?)
    });
    match saved {
        Ok(()) => log::info!("skipping Reamio {version}"),
        Err(err) => log::warn!("could not save the skipped update: {err}"),
    }
    BUSY.store(false, Ordering::SeqCst);
}

fn skipped_version<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    let text = fs::read_to_string(skipped_version_file(app).ok()?).ok()?;
    Some(text.trim().to_string())
}

fn skipped_version_file<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join(SKIPPED_VERSION_FILE))
}

async fn install<R: Runtime>(app: AppHandle<R>, update: Update) {
    log::info!("downloading Reamio {}", update.version);
    tray::set_update_status(&app, Some("Downloading update…"));
    let mut downloaded = 0u64;
    let mut shown_percent = None;
    let result = update
        .download_and_install(
            |chunk, total| {
                downloaded += chunk as u64;
                let Some(percent) = total.filter(|&t| t > 0).map(|t| downloaded * 100 / t) else {
                    return;
                };
                if shown_percent != Some(percent) {
                    shown_percent = Some(percent);
                    tray::set_update_status(&app, Some(&format!("Downloading update… {percent}%")));
                }
            },
            || tray::set_update_status(&app, Some("Installing update…")),
        )
        .await;
    match result {
        Ok(()) => {
            log::info!("installed Reamio {}, restarting", update.version);
            app.request_restart();
        }
        Err(err) => {
            log::error!("could not install the update: {err}");
            tray::set_update_status(&app, None);
            BUSY.store(false, Ordering::SeqCst);
            message(&app, "Update failed", &err.to_string())
                .kind(MessageDialogKind::Error)
                .show(|_| {});
        }
    }
}

fn message<R: Runtime>(app: &AppHandle<R>, title: &str, text: &str) -> MessageDialogBuilder<R> {
    let dialog = app.dialog().message(text).title(title);
    match app.get_webview_window(MAIN_WINDOW) {
        Some(window) => dialog.parent(&window),
        None => dialog,
    }
}
