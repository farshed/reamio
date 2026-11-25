use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::tray;
use crate::window::MAIN_WINDOW;

static BUSY: AtomicBool = AtomicBool::new(false);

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
                Ok(Some(update)) => return offer(&app, update),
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
        .buttons(MessageDialogButtons::OkCancelCustom("Update".into(), "Later".into()))
        .show(move |accepted| {
            if accepted {
                tauri::async_runtime::spawn(install(app, update));
            } else {
                BUSY.store(false, Ordering::SeqCst);
            }
        });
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
