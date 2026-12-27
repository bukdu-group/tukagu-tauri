# Tukagu for Tauri 2

Add licensing to a macOS or Windows desktop app. The Rust plugin handles the
native client and browser sign-in. Use the TypeScript API with your frontend,
or use the included Svelte 5 activation and EULA screens.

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

With Core 0.7.0 and SDK 0.5.0 or later, `LicenseGate` lets the user choose
which device to replace when a seat reaches its limit. For a custom UI, show
the returned `devices` and pass the selected ID to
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
   The Tauri identifier must match the registered product, with a positive major version.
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
   In Svelte 5, wrap the licensed part of your app at its root.

```svelte
<script lang="ts">
  import { LicenseGate } from "@tukagu/tauri/svelte";
  import Editor from "./Editor.svelte";
</script>

<LicenseGate appName="Example Editor">
  <Editor />
</LicenseGate>
```

For a custom UI, subscribe with `onLicenseState(handler)` before calling `loadLicense()`
from `@tukagu/tauri`. In Rust, guard each paid operation with `require_license()`
or `require_feature(...)` on the plugin's managed `Client`.

[Svelte and state events](frontend/svelte/README.md) · [TypeScript API](frontend/shared/index.ts) ·
[SDK releases](https://github.com/bukdu-group/tukagu-releases/releases)
