fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "choose_workspace",
            "installed_apps",
            "keep_awake",
            "notify_attention",
            "open_in_app",
            "open_session_window",
            "open_workspace_path",
            "save_file",
            "show_preview",
            "workspace_boot_failed",
        ]),
    ))
    .expect("Cannot build desktop permissions");
}
