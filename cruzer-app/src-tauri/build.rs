fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["open_checkpoints"])),
    )
    .expect("échec de la préparation de Tauri")
}
