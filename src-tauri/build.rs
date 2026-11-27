fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(
            tauri_build::AppManifest::new().commands(&[
                "get_usage_data",
                "refresh_usage_data",
                "get_network_info",
                "set_window_mode",
            ]),
        ),
    )
    .unwrap();
}
