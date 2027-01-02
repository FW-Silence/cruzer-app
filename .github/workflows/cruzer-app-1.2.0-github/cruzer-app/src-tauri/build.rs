fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["show_checkpoints", "hide_checkpoints", "app_version", "install_update"])),
    )
    .expect("échec de la préparation de Tauri")
}
