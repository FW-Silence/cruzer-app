// Fonctions propres au PC : zone de notification, raccourci, premier plan,
// démarrage avec Windows, rappel de réinitialisation et mise à jour
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri_plugin_notification::NotificationExt;

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn toggle_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) && window.is_focused().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main(app);
        }
    }
}

// Semaine de jeu en cours : elle change le mardi à 17 h UTC
fn week() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    now.saturating_sub(5 * 86_400 + 17 * 3_600) / 604_800
}

pub fn extend(builder: tauri::Builder<Wry>) -> tauri::Builder<Wry> {
    builder
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        // Fermer la fenêtre la range dans la zone de notification
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .setup(|app| {
            let handle = app.handle();
            let auto = handle.autolaunch().is_enabled().unwrap_or(false);
            let open = MenuItem::with_id(app, "open", "Ouvrir Cruzer (Ctrl+Maj+C)", true, None::<&str>)?;
            let checkpoints = MenuItem::with_id(app, "checkpoints", "Checkpoints", true, None::<&str>)?;
            let top = CheckMenuItem::with_id(app, "top", "Toujours au premier plan", true, false, None::<&str>)?;
            let start = CheckMenuItem::with_id(app, "start", "Démarrer avec Windows", true, auto, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &checkpoints, &top, &start, &quit])?;

            let mut tray = TrayIconBuilder::new().tooltip("Cruzer").menu(&menu).on_menu_event(
                move |app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "checkpoints" => {
                        let app = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let _ = crate::show_checkpoints(&app);
                        });
                    }
                    "top" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.set_always_on_top(top.is_checked().unwrap_or(false));
                        }
                    }
                    "start" => {
                        let manager = app.autolaunch();
                        let _ = if start.is_checked().unwrap_or(false) {
                            manager.enable()
                        } else {
                            manager.disable()
                        };
                    }
                    "quit" => app.exit(0),
                    _ => {}
                },
            );
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // Le raccourci peut déjà être pris par un autre programme : on continue sans lui
            let _ = handle.global_shortcut().on_shortcut("ctrl+shift+c", |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    toggle_main(app);
                }
            });

            let notifier = handle.clone();
            std::thread::spawn(move || {
                let mut current = week();
                loop {
                    std::thread::sleep(Duration::from_secs(60));
                    if week() != current {
                        current = week();
                        let _ = notifier
                            .notification()
                            .builder()
                            .title("Cruzer")
                            .body("Réinitialisation hebdomadaire de Destiny 2 !")
                            .show();
                    }
                }
            });

            // Mise à jour automatique, seulement si la signature a été configurée
            if app.config().plugins.0.contains_key("updater") {
                app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = update(handle).await {
                        eprintln!("Mise à jour impossible : {e}");
                    }
                });
            }
            Ok(())
        })
}

async fn update(app: AppHandle) -> tauri_plugin_updater::Result<()> {
    use tauri_plugin_updater::UpdaterExt;
    if let Some(found) = app.updater()?.check().await? {
        found.download_and_install(|_, _| {}, || {}).await?;
        app.restart();
    }
    Ok(())
}
