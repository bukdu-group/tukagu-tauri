# Tukagu for Tauri 2

Add licensing to a macOS or Windows desktop app. The Rust plugin handles the
native client and browser sign-in. Build the licensing screens in your
frontend using the TypeScript API and the [SDK guide](AGENTS.md).

After `tukagu setup` and `tukagu verify`, give a coding agent the installed
`.tukagu/AGENTS.md` and this prompt.

> Integrate Tukagu in my Tauri app using the guide. Use the registered product
> configuration, guard paid Rust commands, add activation UI, verify the static
> SDK in CI and sign the final host executable in the release workflow.

## Core and SDK versions

Setup pins Core and the SDK independently in `tukagu.json`. Commit that file,
both public keys, dependency changes and the updated `.gitignore`. Keep
generated files and links under `.tukagu/` local. Run `tukagu setup` on
each build machine before installing frontend dependencies or building.
A configured checkout needs no login. Cargo runs `tukagu verify` offline.
Run `tukagu update` in the project to update the CLI, Core and SDK together.
Outside a project it updates only the CLI. To update one component, use
`tukagu update cli`, `tukagu update core` or `tukagu update sdk`.
To pin an exact version use `tukagu use core X.Y.Z` or `tukagu use sdk X.Y.Z`.
The Tauri SDK version covers the frontend and backend. Each Tauri release
includes the Rust wrapper pinned in `backend/rust-sdk.json`. A new Rust
release leaves existing Tauri projects unchanged.

When a seat reaches its device limit, show
a table of device names, short IDs and local offline expiration times.
Convert `device.offline_until` from Unix seconds and show “Unknown” for a
null or missing value. After confirmation pass the selected ID to
`confirmLicenseActivationReplacement(replacementToken, device.id)`.
Single-device prompts still accept just the token.

For a Rust adapter outside `.tukagu/rust`, set `TUKAGU_PROJECT` to the
absolute path of the directory containing `tukagu.json` before running Cargo.

## Quick start

1. Follow the [CLI guide](https://tukagu.com/developers/#cli).
   Run `tukagu setup .` at the app root and approve access in the browser if asked.
   Use your package manager to refresh the frontend lockfile.
   Merge [window permissions](config/capabilities.json) for trusted windows.
2. Check the public tenant ID in the generated settings.
   The Tauri identifier must match the registered product. Keep the app's
   existing package version, including `0.x` versions.
   The plugin uses `app.path().app_data_dir()/licensing` as its license root.
   Set `plugins.tukagu.licenseDataDir` to an absolute path to override it.
   For a path known only at runtime, call `init_with_directories(host_key,
   root_key, license_data_dir, legacy_data_dir, terms)` instead of `init`.
   The runtime override takes priority over the plugin setting. If neither
   is supplied and Tauri cannot resolve a directory, Core uses the OS data
   directory plus `<appId>/licensing`. Core adds a per-product namespace.
3. Add `.plugin(tauri_plugin_tukagu::init(include_str!("../../tukagu-host.pub"), include_str!("../../tukagu-root.pub")))` to your Tauri builder.
   To upgrade an existing v1 installation, use `init_with_migration(host_key,
   root_key, legacy_data_dir, terms)` with the previous absolute profile path
   and optional EULA. Allow a connection on first launch.
4. Run `tukagu register <executable>` after platform signing and before distributing. Each new build needs one online check.
5. Implement the [default licensing layouts](AGENTS.md#default-licensing-layouts)
   with your app's components. If terms are enabled, check acceptance first.
   Then subscribe with `onLicenseState(handler)` before calling `loadLicense()`
   from `@tukagu/tauri`. In Rust, guard each paid operation with `require_license()`
   or `require_feature(...)` on the plugin's managed `Client`.

[State events](AGENTS.md#6-connect-the-frontend) · [TypeScript API](frontend/shared/index.ts) ·
[SDK releases](https://github.com/bukdu-group/tukagu-releases/releases)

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
Activation keys are case-insensitive. Try `tukagu-test-success` and
`TuKaGu-TeSt-LiMiT` to check lowercase and mixed-case input.

| Test activation key | Expected result |
| --- | --- |
| `TUKAGU-TEST-SUCCESS` | Activate and allow licensed work |
| `TUKAGU-TEST-EXPIRED` | Expire the license and deny access |
| `TUKAGU-TEST-REVOKED` | Revoke the license and deny access |
| `TUKAGU-TEST-LIMIT` | Select Test laptop to see the retry time for its remaining hour of offline access. Then select Test desktop to transfer immediately |
| `TUKAGU-TEST-OCCUPIED` | Show a slot occupied by an offline device, with a retry time one hour from now |
| `TUKAGU-TEST-ERROR` | Simulate a network error without changing the license |

Use any other dummy value to test an invalid key. Never enter a real key.

Use `tukagu dev set` with one or more options. It validates the whole command and
writes `tukagu-dev.json` once. Omitted settings and the build mode stay unchanged.
Use `--project DIR` to target a different checkout.

```sh
tukagu dev set --eula accepted --license unlicensed
tukagu dev set --license licensed --network offline --features core,export
```

| Option | Values | Initial setting |
| --- | --- | --- |
| `--eula` | `unaccepted`, `accepted` | `unaccepted` |
| `--license` | `licensed`, `unlicensed`, `expired`, `revoked` | `unlicensed` |
| `--auth` | `activation-key`, `sso` | `activation-key` |
| `--network` | `online`, `offline` | `online` |
| `--features` | Comma-separated list such as `core,export`. Use `--features=` to clear the list. | `core` |

For browser testing, run `tukagu dev set --auth sso --license unlicensed --network online`
and open sign-in. The temporary loopback page offers test outcomes, including
cancellation. It requires no credentials and expires after two minutes.

Use `tukagu dev status` to inspect the settings. `tukagu dev reset` restores
the initial settings and keeps the current build selection. Acceptance and
activation persist across launches. CLI changes apply to the running Dev
Core on the next read and through its change listener. Use the app's
normal reload flow for screens that read consent or activation method once.
Try `tukagu dev set --license revoked` during a licensed operation and verify
that the next protected action is denied. Simulated offline operation keeps
an existing grant and prevents new activation. No test operation consumes
a seat or contacts the production service.

**Before distribution**, run `tukagu dev off`, rebuild, perform platform
signing and run `tukagu register --auto --dry-run` on the final package's
executable or release folder. Registration checks the actual binary. Changing
the setting leaves existing binaries unchanged. Never ship a Dev Core build.
