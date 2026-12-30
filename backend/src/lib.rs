//! Tauri 2 desktop adapter for the Tukagu Rust SDK.
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::{
    plugin::{Builder, TauriPlugin},
    AppHandle, Emitter, Manager, RunEvent, Runtime, State, WindowEvent,
};
pub use tukagu::{
    Client, Config, Error, Eula, EulaState, LatestDownloadInfo, LicenseActivationResult,
    LicenseControlResponse, LicenseState, ReplacementDevice, Settings, EULA_TEMPLATE,
};

async fn blocking<T: Send + 'static>(
    client: State<'_, Client>,
    f: impl FnOnce(Client) -> tukagu::Result<T> + Send + 'static,
) -> Result<T, tukagu::Error> {
    let client = client.inner().clone();
    tauri::async_runtime::spawn_blocking(move || f(client))
        .await
        .map_err(|_| tukagu::Error::new("internal_error", "Licensing task failed."))?
}

#[tauri::command]
async fn license_load(client: State<'_, Client>) -> Result<LicenseState, tukagu::Error> {
    blocking(client, |c| c.load()).await
}

#[tauri::command]
async fn license_cached(client: State<'_, Client>) -> Result<LicenseState, tukagu::Error> {
    blocking(client, |c| c.cached()).await
}

#[tauri::command]
async fn license_control(
    client: State<'_, Client>,
) -> Result<LicenseControlResponse, tukagu::Error> {
    blocking(client, |c| c.control()).await
}

#[tauri::command]
async fn license_start_login(
    client: State<'_, Client>,
) -> Result<LicenseActivationResult, tukagu::Error> {
    blocking(client, |c| {
        c.start_login(|url| tauri_plugin_opener::open_url(url, None::<&str>).is_ok())
    })
    .await
}

#[tauri::command]
async fn license_activate_key_start(
    client: State<'_, Client>,
    email: String,
    activation_key: String,
) -> Result<LicenseActivationResult, tukagu::Error> {
    blocking(client, move |c| c.activate_key(&email, &activation_key)).await
}

#[tauri::command]
async fn license_activate_key_confirm(
    client: State<'_, Client>,
    replacement_token: String,
    device_id: Option<String>,
) -> Result<LicenseActivationResult, tukagu::Error> {
    blocking(client, move |c| match device_id {
        Some(id) => c.confirm_replacement_for_device(&replacement_token, &id),
        None => c.confirm_replacement(&replacement_token),
    })
    .await
}

#[tauri::command]
async fn license_deactivate(client: State<'_, Client>) -> Result<LicenseState, tukagu::Error> {
    blocking(client, |c| c.deactivate()).await
}

#[tauri::command]
async fn license_latest_download_info(
    client: State<'_, Client>,
    os: String,
) -> Result<LatestDownloadInfo, tukagu::Error> {
    blocking(client, move |c| c.latest_download_info(&os)).await
}

#[tauri::command]
async fn license_heartbeat(client: State<'_, Client>) -> Result<(), tukagu::Error> {
    blocking(client, |c| c.heartbeat()).await
}

#[tauri::command]
async fn eula_status(client: State<'_, Client>) -> Result<EulaState, tukagu::Error> {
    blocking(client, |c| c.eula_status()).await
}

#[tauri::command]
async fn eula_accept<R: Runtime>(
    app: AppHandle<R>,
    client: State<'_, Client>,
) -> Result<EulaState, tukagu::Error> {
    let state = blocking(client, |c| c.eula_accept()).await?;
    let _ = app.emit("tukagu://eula-state", &state);
    Ok(state)
}

fn listen<R: Runtime>(
    app: AppHandle<R>,
    client: Client,
    stop: Arc<AtomicBool>,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("tukagu-events".into())
        .spawn(move || {
            while !stop.load(Ordering::Acquire) {
                match client.wait_for_change(Duration::from_secs(1)) {
                    Ok(Some(state)) => {
                        let _ = app.emit("tukagu://license-state", state);
                    }
                    Ok(None) => {}
                    Err(e) => {
                        eprintln!("Tukagu event listener failed. {e}");
                        break;
                    }
                }
            }
        })?;
    Ok(())
}

pub fn init<R: Runtime>(
    host_key: &'static str,
    root_key: &'static str,
) -> TauriPlugin<R, Settings> {
    build(host_key, root_key, None, None, None)
}

/// Supply final terms from the host binary, for example with include_str!().
pub fn init_with_eula<R: Runtime>(
    host_key: &'static str,
    root_key: &'static str,
    eula: Eula,
) -> TauriPlugin<R, Settings> {
    build(host_key, root_key, Some(eula), None, None)
}

/// Upgrade a v1 installation using the directory selected by the native host.
pub fn init_with_migration<R: Runtime>(
    host_key: &'static str,
    root_key: &'static str,
    legacy_data_dir: PathBuf,
    eula: Option<Eula>,
) -> TauriPlugin<R, Settings> {
    build(host_key, root_key, eula, Some(legacy_data_dir), None)
}

/// Set an absolute license storage root at runtime, e.g. for a custom profile.
/// The optional legacy directory is a separate, read-only import source.
pub fn init_with_directories<R: Runtime>(
    host_key: &'static str,
    root_key: &'static str,
    license_data_dir: PathBuf,
    legacy_data_dir: Option<PathBuf>,
    eula: Option<Eula>,
) -> TauriPlugin<R, Settings> {
    build(
        host_key,
        root_key,
        eula,
        legacy_data_dir,
        Some(license_data_dir),
    )
}

fn storage_root(
    explicit: Option<PathBuf>,
    app_dir: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    // Leave the field unset when Tauri has no directory. Core can use the app ID.
    explicit.or_else(|| app_dir().map(|path| path.join("licensing")))
}

fn build<R: Runtime>(
    host_key: &'static str,
    root_key: &'static str,
    terms: Option<Eula>,
    legacy_data_dir: Option<PathBuf>,
    license_data_dir: Option<PathBuf>,
) -> TauriPlugin<R, Settings> {
    let stop = Arc::new(AtomicBool::new(false));
    let listener_stop = stop.clone();
    Builder::<R, Settings>::new("tukagu")
        .setup(move |app, api| {
            let mut settings = api.config().clone();
            settings.license_data_dir =
                storage_root(license_data_dir.or(settings.license_data_dir), || {
                    app.path().app_data_dir().ok()
                });
            if let Some(terms) = terms {
                if settings.eula.is_some() {
                    return Err("Supply the EULA only once.".into());
                }
                settings.eula = Some(terms);
            }
            let config = Config {
                app_id: app.config().identifier.clone(),
                app_version: app.package_info().version.to_string(),
                legacy_data_dir,
                settings,
            };
            let client = Client::open(config, host_key, root_key)?;
            if !app.manage(client.clone()) {
                return Err("Tukagu client already registered.".into());
            }
            listen(app.clone(), client, listener_stop)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            license_load,
            license_cached,
            license_control,
            license_start_login,
            license_activate_key_start,
            license_activate_key_confirm,
            license_deactivate,
            license_latest_download_info,
            license_heartbeat,
            eula_status,
            eula_accept
        ])
        .on_event(move |app, event| match event {
            RunEvent::Exit => stop.store(true, Ordering::Release),
            RunEvent::Resumed
            | RunEvent::WindowEvent {
                event: WindowEvent::Focused(true),
                ..
            } => {
                if let Some(client) = app.try_state::<Client>() {
                    let client = client.inner().clone();
                    tauri::async_runtime::spawn_blocking(move || {
                        let _ = client.resume();
                    });
                }
            }
            _ => {}
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_storage_precedes_tauri_and_missing_framework_path_defers_to_core() {
        let base = std::env::temp_dir().join("editor");
        let custom = base.join("custom");
        assert_eq!(
            storage_root(Some(custom.clone()), || panic!(
                "unexpected framework lookup"
            )),
            Some(custom)
        );
        assert_eq!(
            storage_root(None, || Some(base.clone())),
            Some(base.join("licensing"))
        );
        assert_eq!(storage_root(None, || None), None);
    }
}
