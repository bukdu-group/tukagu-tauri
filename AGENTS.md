# Integrate Tukagu into a Tauri 2 desktop app

Use this guide to install Tukagu in the developer's application. Make changes
in the host repository. Examples assume a frontend at the app root and a
native crate in `src-tauri/`. Adjust for the actual workspace. Resolve document
links relative to this guide.

## 1. Inspect the host

- Verify Tauri 2 in the app manifest and identify the Rust builder, Tauri
  config, platform overrides, enabled capabilities and real window labels.
  Find the frontend entry point, package manager, lockfiles and release workflow.
  For Rust desktop apps outside Tauri, use the
  guide installed by `tukagu setup` in the Rust project’s `.tukagu/AGENTS.md`.
- Target macOS and Windows. In a shared desktop/mobile project, scope the
  plugin dependency, registration, resources and UI to supported desktop
  targets. Preserve existing mobile purchase flows. Report unsupported targets.
- Trace startup from the splash screen or tray to the main window. Locate
  existing licensing, route guards, background jobs, deep links and commands.
  Identify the operations that must be protected even when the UI is hidden.
- Confirm the registered app ID, paid operations and any required feature names.
  Confirm whether the whole app requires a license or free features should
  remain available. Ask only for missing product decisions.
  Use developer-approved terms if a EULA is required.

## 2. Set up the project

This guide ships with the signed SDK in `.tukagu/AGENTS.md`. After setup,
run `tukagu verify .` before using it. If setup and verification just
succeeded, continue with the integration steps below.
Check `tukagu --version` and confirm `tukagu install --help` lists `--framework`.
For installation or command help, fetch the
[CLI reference](https://tukagu.com/developers/cli.md) with a shell tool.
Use the latest signed CLI and install GnuPG if missing.
For first setup, reuse the session, business and product already confirmed
in this workflow. Skip discovery for a configured checkout.

If needed, run `tukagu login` and wait for the developer to click Authorize.
On a headless machine, have them run `tukagu login --no-browser` privately.
Never control the browser or share codes or credentials.
For discovery, run `tukagu business list` first. If empty, offer a trial
with `tukagu business create --trial` or help them accept an invitation.
Wait for confirmation and list again. Use a sole business automatically.
For several, ask by name and run `tukagu business select "NAME"`.
Run `tukagu product list` before creating anything. Use `tukagu product create`
with explicit flags only for a confirmed new product.

Run from the project root containing `src-tauri`. Match the Tauri identifier.
Use the confirmed app ID for first setup. On a configured checkout or in CI,
omit `--app` and `--tenant` and restore the pinned core without login.

```sh
tukagu setup . --app APP_ID
tukagu verify .
```

Review the pinned sources under `.tukagu/`, the desktop Cargo dependency
and the local `@tukagu/tauri` frontend dependency. Run the host package
manager to refresh its installation and lockfile. Commit `tukagu.json` at
the app root beside `src-tauri`, both public keys and `.gitignore` changes.
Keep generated adapters local. Run setup before package installation in CI.
Use `tukagu update sdk` for requested SDK updates. Cargo runs `tukagu verify` offline through
the Rust adapter. Use
`tukagu update core` only for a requested core upgrade. Stop on missing
or unverified assets. The plugin re-exports the Rust SDK’s `Client`.

## 3. Configure Tauri and the release pipeline

The plugin statically links Tukagu. Remove previous Tukagu library resources.
Setup writes `tukagu-host.pub` and `tukagu-root.pub` at the project root.
Setup automatically verifies the tukagu.com issuer key. Only public
keys go in native code. Preserve all existing terms and licensing UI.
Run `tukagu register <executable>` on the final signed and timestamped EXE
or `.app/Contents/MacOS/<executable>` in the trusted release job. Keep secret files and
the app manage token in the trusted release environment. Preserve the existing
Tauri signing, bundling and updater steps. Check the installed executable’s
digest. Use Dev Core for offline simulation. Use a disposable test product
for end-to-end checks of registered production builds.

Check setup’s merged configuration against `.tukagu/tauri/config/tauri.conf.json.snippet`. Preserve other plugins and resources, including
any resource map. Use the registered values.

```json
{
  "plugins": {
    "tukagu": {
      "apiBase": "https://tukagu.com",
      "publicTenantId": "your-public-tenant",
      "protocol": "v2",
      "heartbeatFrequency": 0
    }
  }
}
```

- Keep `apiBase` at `https://tukagu.com` and the tenant ID exactly as registered.
- The plugin reads the app ID from Tauri's `identifier` and the version from
  its package information. Verify both against the product. A positive major
  version is required. Ask about mismatches before changing the product identity.
- License storage defaults to Tauri’s app data directory under `licensing`.
  For a custom root, use an absolute `plugins.tukagu.licenseDataDir` or
  supply the path at runtime with `init_with_directories(host_key, root_key,
  license_data_dir, legacy_data_dir, terms)`. The runtime path takes priority.
  Keep the legacy profile separate as a read-only import source.
- Leave `heartbeatFrequency` at zero unless the product calls for a heartbeat
  interval in seconds. The native client owns storage, refresh and expiry.
  Keep server secrets, activation keys and signing material out of config.

Merge `.tukagu/tauri/config/capabilities.json` into the permissions
for trusted local windows that use licensing. Replace `main` with actual labels.
Include `tukagu:default`, `core:event:allow-listen` and `core:event:allow-unlisten`
where needed. Check any explicit capability allowlist and keep the permissions
scoped to those windows. The default set includes activation, deactivation
and EULA acceptance. Leave remote web content outside that scope.

## 4. Register the plugin and protect native work

Define `const HOST_KEY: &str = include_str!("../../tukagu-host.pub");` and
`const ROOT_KEY: &str = include_str!("../../tukagu-root.pub");` in the Rust entry point.
For v1 upgrades use `init_with_migration(HOST_KEY, ROOT_KEY, legacy_data_dir, terms)`
in place of the regular initializer. Pass the absolute path to the previous
profile containing p1 and p3, and `Option<Eula>`. Preserve the registered app
ID and assigned tenant. Verify a first online refresh on the existing seat
and a second offline launch. Leave the old files untouched.
For a new install add `.plugin(tauri_plugin_tukagu::init(HOST_KEY, ROOT_KEY))` once to the existing builder before
it runs. Preserve the app's setup, command registration and lifecycle hooks.
The plugin handles browser opening, wake and focus events, and license updates.

Place each guard at the start of the protected native operation, before its
first side effect. In the example below, `render_report` is the host's existing
operation and `export` is a product-defined feature. Adapt both to the app.

```rust
#[tauri::command]
fn export_report(
    client: tauri::State<'_, tauri_plugin_tukagu::Client>,
    report_id: String,
) -> Result<Vec<u8>, String> {
    client.require_feature("export").map_err(|e| e.to_string())?;
    render_report(&report_id)
}
```

Use `client.require_license()` for operations available to all licensed users.
Propagate denial immediately. For commands also triggered by menus, tray
actions, shortcuts or workers, put the guard in the shared Rust service and
pass it the managed client. Check queued work when it executes. Keep blocking
network calls off the UI thread. UI state and Tauri events can be imitated
by the webview, so authorize every protected operation in Rust.

## 5. Configure optional consent

When the product has no EULA, use `init(HOST_KEY, ROOT_KEY)` and skip EULA commands and screens.
For an agreement supplied by Rust, replace `init(HOST_KEY, ROOT_KEY)` with
`init_with_eula(HOST_KEY, ROOT_KEY, terms)` using the completed `tauri_plugin_tukagu::Eula`.
For example, with the agreement at `src-tauri/eula.txt` and this code in
`src-tauri/src/lib.rs`, construct the value as follows.

```rust
fn terms() -> tauri_plugin_tukagu::Eula {
    tauri_plugin_tukagu::Eula {
        app_name: "Example Editor".into(),
        company_name: "Example Company".into(),
        version: "1.0".into(),
        text: include_str!("../eula.txt").into(),
        change_summary: String::new(),
    }
}
```

The builder call is `.plugin(tauri_plugin_tukagu::init_with_eula(HOST_KEY, ROOT_KEY, terms()))`.
Supply the agreement once. If the host already supplies `plugins.tukagu.eula`,
use `init(HOST_KEY, ROOT_KEY)` with that configuration. The exported `EULA_TEMPLATE` is a
starting point. Obtain final wording, replace all placeholders, and preserve
the approved version and text. Changing either requires fresh consent.
If consent is a prerequisite for protected native work, check it there too.
The license guard enforces entitlements independently.

## 6. Connect the frontend

Choose one owner for the initial load. Keep protected UI and jobs pending
until the result is known. For a mixed free/paid app, gate the paid area only.

### Svelte 5

Mount the gates once at the stable root of the licensed area. In SvelteKit,
keep access to Tauri APIs in browser lifecycle code. The built-in gates run
their initial checks on mount. With terms enabled, wrap the license gate as
shown below. Omit the outer gate and its import when terms are disabled.

```svelte
<script lang="ts">
  import { EulaGate, LicenseGate } from "@tukagu/tauri/svelte";
  import Editor from "./Editor.svelte";
</script>

<EulaGate>
  <LicenseGate appName="Example Editor" welcomeTitle="Activate Example Editor">
    <Editor />
  </LicenseGate>
</EulaGate>
```

Use the app's own child component and branding. `LicenseGate` also accepts
`logoSrc`, `purchaseUrl` and `activationPrompt`. It subscribes, loads, resolves
the activation method and handles replacement confirmation. Let it own those
calls. See `.tukagu/tauri/frontend/svelte/README.md` for observers.

### Custom UI, including React, Vue and Solid

Import the shared functions from `@tukagu/tauri`. If terms are enabled, read
`getEulaStatus()` first. Show the agreement if needed, await `acceptEula()`
only after an explicit user action, and proceed on confirmed acceptance.

For the main license view, register the listener before loading. This example
returns a synchronous cleanup function so teardown also works during setup.

```ts
import { loadLicense, onLicenseState, type LicenseState } from "@tukagu/tauri";

export function observeLicense(
  render: (state: LicenseState) => void,
  fail: (error: unknown) => void,
) {
  let active = true;
  let receivedUpdate = false;
  let stop: (() => void) | undefined;

  async function start() {
    const unsubscribe = await onLicenseState(state => {
      if (!active) return;
      receivedUpdate = true;
      render(state);
    });
    if (!active) {
      unsubscribe();
      return;
    }
    stop = unsubscribe;
    const initial = await loadLicense();
    if (active && !receivedUpdate) render(initial);
  }

  void start().catch(error => {
    stop?.();
    stop = undefined;
    if (active) fail(error);
  });
  return () => { active = false; stop?.(); stop = undefined; };
}
```

Call the returned cleanup function on unmount and before retrying setup.
Use `isLicenseActive(state)` and `hasLicenseFeature(state, flag)` for display.
Use the shared API for the remaining interactions.

| Situation | Action |
| --- | --- |
| Unlicensed | Read `(await resolveLicenseControl()).license_control_type`. Keep activation and retry accessible. |
| `sso` | Call `startLicenseLogin()` once. The plugin opens the system browser. |
| `activation_key` | Validate email and key, then call `startLicenseActivationKey(email, key)`. Show validation beside each field, mark it with `aria-invalid`, link errors with `aria-describedby` and clear them on edit. |
| `approved` | Apply the returned `state`. If absent, reload. Require an active license to reveal paid UI. |
| `replacement_required` | Show device details and offer cancellation. If multiple devices are offered, require an explicit choice and call `confirmLicenseActivationReplacement(replacement_token, device.id)` after confirmation. For a single device or an older prompt, confirm with just the token. |
| Deactivation | On explicit user request call `deactivateLicense()` and apply its result. With per-seat activation keys, the key stays assigned to the seat. Keep the device active on normal exit. |
| Error or unknown status | Keep paid work blocked and show a retry action. Keep keys, tokens and browser sign-in URLs out of logs. |

### Splash screens and multiple windows

- `onLicenseState(handler)` passes a `LicenseState` directly. It wraps the
  raw Tauri event `tukagu://license-state` (`LICENSE_STATE_EVENT`). Choose one
  form per observer. Raw listeners read `event.payload`.
- The plugin emits `tukagu://eula-state` (`EULA_STATE_EVENT`) after successful
  explicit acceptance. Use `listen<EulaState>` from `@tauri-apps/api/event`
  with the event constant and the `EulaState` type from `@tukagu/tauri`.
- Events have no replay. Secondary windows should subscribe, then read
  `getLicenseCached()` and, if configured, `getEulaStatus()`. Keep newer
  event data if a snapshot arrives late. The initial cached license can be
  unlicensed before the main view has called `loadLicense()`.
- Reveal the main window once it can display the pending gate, agreement,
  activation, app or retry screen. Waiting for a licensed event to dismiss a
  splash can trap first-time users. Keep a route to activation in tray-first apps.

## 7. Verify the integrated application

Run the host's frontend checks, tests and build with its package manager.
Run `cargo check --manifest-path src-tauri/Cargo.toml` and the
host's Rust tests. Launch in development and inspect a packaged build on
each supported target. Verify the installed executable passes its signed manifest check and the
intended windows can use the plugin.

Use a disposable test product for seat changes. Exercise these paths.

- Cold launch without a grant, activation, cancellation of replacement,
  licensed restart, and an unavailable server with and without a valid cache.
- Direct invocation of a protected Rust command while unlicensed, licensed
  without the feature, and licensed with it. Verify side effects occur only
  for allowed calls.
- Resume, expiry, confirmed revocation on refresh and deactivation. Check
  all windows update and remounts leave no duplicate listeners.
- If enabled, verify agreement, relaunch and revised terms. Check the splash
  and tray flows on denial, retry and success.

Report the integration points, protected operations, package versions,
targets exercised and any unverified checks. Consult `.tukagu/tauri/backend/src/lib.rs`
and `.tukagu/tauri/frontend/shared/index.ts` for exact signatures.

## Test licensing locally

Run `tukagu dev on` to set `"mode": "dev"` in `tukagu.json` and rebuild to link
the offline simulator. Run `tukagu dev off` to set `"mode": "prod"`. A missing
mode selects Production Core. These choices apply to both debug and optimized
builds. Projects upgrading from the old `enabled` flag must run `tukagu dev on`
once to select Dev Core.

Runtime scenarios live in `tukagu-dev.json` beside `tukagu.json`. An absent
file uses the initial settings. Scenario changes need no rebuild. Your team
decides whether to commit this file. Never put credentials in it.
For Vite, add `"**/tukagu-dev.json"` to `server.watch.ignored` to prevent
simulator updates from reloading the webview.

```sh
tukagu dev on
tukagu dev reset
tukagu verify --verbose
```

Launch the rebuilt app. For first run, accept the test agreement if present,
then enter `tester@example.test` and one of these Dev Core keys.

| Test activation key | Expected result |
| --- | --- |
| `TUKAGU-TEST-SUCCESS` | Activate and allow licensed work |
| `TUKAGU-TEST-EXPIRED` | Expire the license and deny access |
| `TUKAGU-TEST-REVOKED` | Revoke the license and deny access |
| `TUKAGU-TEST-LIMIT` | Offer to replace a test laptop and activate only after confirmation |
| `TUKAGU-TEST-ERROR` | Simulate a network error without changing the license |

Use any other dummy value to test an invalid key. Never enter a real key.
For browser testing, select `tukagu dev auth sso` with an unlicensed state
and open sign-in. The temporary loopback page offers test outcomes, including
cancellation. It requires no credentials and expires after two minutes.

| Command | Values | Initial setting |
| --- | --- | --- |
| `tukagu dev license` | `licensed`, `unlicensed`, `expired`, `revoked` | `unlicensed` |
| `tukagu dev auth` | `activation-key`, `sso` | `activation-key` |
| `tukagu dev eula` | `unaccepted`, `accepted` | `unaccepted` |
| `tukagu dev network` | `online`, `offline` | `online` |
| `tukagu dev features` | A comma-separated list such as `core,export`, or `--clear` | `core` |

Use `tukagu dev status` to inspect the settings. `tukagu dev reset` restores
the initial settings and keeps the current build selection. Acceptance and
activation persist across launches. CLI changes apply to the running Dev
Core on the next read and through its change listener. Use the app's
normal reload flow for screens that read consent or activation method once.
Try `tukagu dev license revoked` during a licensed operation and verify
that the next protected action is denied. Simulated offline operation keeps
an existing grant and prevents new activation. No test operation consumes
a seat or contacts the production service.

**Before distribution**, run `tukagu dev off`, rebuild, perform platform
signing and run `tukagu register --auto --dry-run` on the final package's
executable or release folder. Registration checks the actual binary. Changing
the setting leaves existing binaries unchanged. Never ship a Dev Core build.
