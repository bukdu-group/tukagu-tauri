const COMMANDS: &[&str] = &[
    "license_load",
    "license_cached",
    "license_control",
    "license_start_login",
    "license_activate_key_start",
    "license_activate_key_confirm",
    "license_deactivate",
    "license_latest_download_info",
    "license_heartbeat",
    "eula_status",
    "eula_accept",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).build();
}
