//! Tauri 2 desktop adapter for the Tukagu Rust SDK.
use std::{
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
    Client, Config, Eula, EulaState, LatestDownloadInfo, LicenseActivationResult,
    LicenseControlResponse, LicenseState, Settings, EULA_TEMPLATE,
};

async fn blocking<T: Send + 'static>(
    client: State<'_, Client>,
    f: impl FnOnce(Client) -> tukagu::Result<T> + Send + 'static,
) -> Result<T, String> {
    let client = client.inner().clone();
    tauri::async_runtime::spawn_blocking(move || f(client))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn license_load(client: State<'_, Client>) -> Result<LicenseState, String> {
    blocking(client, |c| c.load()).await
}

#[tauri::command]
async fn license_cached(client: State<'_, Client>) -> Result<LicenseState, String> {
    blocking(client, |c| c.cached()).await
}

#[tauri::command]
async fn license_control(client: State<'_, Client>) -> Result<LicenseControlResponse, String> {
    blocking(client, |c| c.control()).await
}

#[tauri::command]
async fn license_start_login(client: State<'_, Client>) -> Result<LicenseActivationResult, String> {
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
) -> Result<LicenseActivationResult, String> {
    blocking(client, move |c| c.activate_key(&email, &activation_key)).await
}

#[tauri::command]
async fn license_activate_key_confirm(
    client: State<'_, Client>,
    replacement_token: String,
) -> Result<LicenseActivationResult, String> {
    blocking(client, move |c| c.confirm_replacement(&replacement_token)).await
}

#[tauri::command]
async fn license_deactivate(client: State<'_, Client>) -> Result<LicenseState, String> {
    blocking(client, |c| c.deactivate()).await
}

#[tauri::command]
async fn license_latest_download_info(
    client: State<'_, Client>,
    os: String,
) -> Result<LatestDownloadInfo, String> {
    blocking(client, move |c| c.latest_download_info(&os)).await
}

#[tauri::command]
async fn license_heartbeat(client: State<'_, Client>) -> Result<(), String> {
    blocking(client, |c| c.heartbeat()).await
}

#[tauri::command]
async fn eula_status(client: State<'_, Client>) -> Result<EulaState, String> {
    blocking(client, |c| c.eula_status()).await
}

#[tauri::command]
async fn eula_accept<R: Runtime>(
    app: AppHandle<R>,
    client: State<'_, Client>,
) -> Result<EulaState, String> {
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

pub fn init<R: Runtime>() -> TauriPlugin<R, Settings> {
    build(None, None)
}

/// Supply final terms from the host binary, for example with include_str!().
pub fn init_with_eula<R: Runtime>(eula: Eula) -> TauriPlugin<R, Settings> {
    build(Some(eula), None)
}

/// Upgrade a v1 installation using the directory selected by the native host.
pub fn init_with_migration<R: Runtime>(
    legacy_data_dir: std::path::PathBuf,
    eula: Option<Eula>,
) -> TauriPlugin<R, Settings> {
    build(eula, Some(legacy_data_dir))
}

fn build<R: Runtime>(
    terms: Option<Eula>,
    legacy_data_dir: Option<std::path::PathBuf>,
) -> TauriPlugin<R, Settings> {
    let stop = Arc::new(AtomicBool::new(false));
    let listener_stop = stop.clone();
    Builder::<R, Settings>::new("tukagu")
        .setup(move |app, api| {
            let mut settings = api.config().clone();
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
            let filename = if cfg!(windows) {
                "tukagu_core.dll"
            } else {
                "libtukagu_core.dylib"
            };
            let path = app.path().resource_dir()?.join("tukagu").join(filename);
            // SAFETY: the host bundles this native library as a trusted application resource.
            // Neither an IPC argument nor remote configuration can select a library path.
            let client = unsafe { Client::open(path, config) }?;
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
