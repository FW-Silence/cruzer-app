use tauri::Manager;

#[cfg(desktop)]
mod desktop;

const CHECKPOINTS: &str = "https://d2checkpoint.com";

// Les checkpoints s'affichent dans la fenêtre principale, à l'emplacement prévu par la page
#[cfg(desktop)]
#[tauri::command]
async fn show_checkpoints(app: tauri::AppHandle, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    let position = tauri::LogicalPosition::new(x, y);
    let size = tauri::LogicalSize::new(width.max(1.0), height.max(1.0));
    let result = (|| -> tauri::Result<()> {
        if let Some(view) = app.get_webview("checkpoints") {
            view.set_position(position)?;
            view.set_size(size)?;
            view.show()?;
        } else if let Some(window) = app.get_window("main") {
            let url = tauri::WebviewUrl::External(CHECKPOINTS.parse().expect("adresse valide"));
            window.add_child(tauri::webview::WebviewBuilder::new("checkpoints", url), position, size)?;
        }
        Ok(())
    })();
    result.map_err(|e| e.to_string())
}

// Sur téléphone : même écran, le bouton retour ramène à Cruzer
#[cfg(mobile)]
#[tauri::command]
async fn show_checkpoints(app: tauri::AppHandle, x: f64, y: f64, width: f64, height: f64) -> Result<(), String> {
    let _ = (x, y, width, height);
    if let Some(window) = app.get_webview_window("main") {
        window.eval(&format!("location.href='{CHECKPOINTS}'")).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
async fn hide_checkpoints(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    if let Some(view) = app.get_webview("checkpoints") {
        view.hide().map_err(|e| e.to_string())?;
    }
    #[cfg(mobile)]
    let _ = app;
    Ok(())
}

#[tauri::command]
fn app_version(app: tauri::AppHandle) -> String {
    app.package_info().version.to_string()
}

// Installe la nouvelle version, quand la signature des mises à jour est configurée
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(desktop)]
    return desktop::update(app).await;
    #[cfg(mobile)]
    {
        let _ = app;
        Err("indisponible sur téléphone".into())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // Les liens externes (Discord) s'ouvrent dans le navigateur
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![show_checkpoints, hide_checkpoints, app_version, install_update]);

    #[cfg(desktop)]
    let builder = desktop::extend(builder);

    builder
        .run(tauri::generate_context!())
        .expect("impossible de lancer Cruzer");
}
