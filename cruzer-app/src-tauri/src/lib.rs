use tauri::Manager;

#[cfg(desktop)]
mod desktop;

const CHECKPOINTS: &str = "https://d2checkpoint.com";

// Le site D2Checkpoint, tel quel, dans une fenêtre de l'application
fn show_checkpoints(app: &tauri::AppHandle) -> tauri::Result<()> {
    #[cfg(desktop)]
    {
        if let Some(window) = app.get_webview_window("checkpoints") {
            window.show()?;
            window.set_focus()?;
        } else {
            let url = tauri::WebviewUrl::External(CHECKPOINTS.parse().expect("adresse valide"));
            tauri::WebviewWindowBuilder::new(app, "checkpoints", url)
                .title("Cruzer · Checkpoints (D2Checkpoint)")
                .inner_size(1100.0, 800.0)
                .build()?;
        }
    }
    // Sur téléphone : même écran, le bouton retour ramène à Cruzer
    #[cfg(mobile)]
    if let Some(window) = app.get_webview_window("main") {
        window.eval(&format!("location.href='{CHECKPOINTS}'"))?;
    }
    Ok(())
}

#[tauri::command]
async fn open_checkpoints(app: tauri::AppHandle) -> Result<(), String> {
    show_checkpoints(&app).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // Les liens externes (Discord) s'ouvrent dans le navigateur
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_checkpoints]);

    #[cfg(desktop)]
    let builder = desktop::extend(builder);

    builder
        .run(tauri::generate_context!())
        .expect("impossible de lancer Cruzer");
}
