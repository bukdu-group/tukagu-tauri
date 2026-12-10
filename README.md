# Tukagu for Tauri 2

Add licensing to a macOS or Windows desktop app. The Rust plugin handles the
native client and browser sign-in. Use the TypeScript API with your frontend,
or use the included Svelte 5 activation and EULA screens.

## Quick start

Set `TUKAGU_REV` to the full commit SHA of a [Tukagu Tauri revision](https://github.com/bukdu-group/tukagu-tauri/commits/main/)
with a matching [native library](https://github.com/bukdu-group/tukagu-rust/releases).
Install both packages from that commit in your app root.

```sh
cargo add tauri-plugin-tukagu --manifest-path src-tauri/Cargo.toml \
  --git https://github.com/bukdu-group/tukagu-tauri.git --rev "${TUKAGU_REV}"
npm install "github:bukdu-group/tukagu-tauri#${TUKAGU_REV}" @tauri-apps/api@^2
```

1. Put the verified `libtukagu_core.dylib` (macOS) or `tukagu_core.dll` (Windows)
   in `src-tauri/tukagu/`. Merge the [plugin and resource settings](config/tauri.conf.json.snippet)
   and [window permissions](config/capabilities.json) for trusted windows.
2. Set the HTTPS origin and public tenant ID. Check that Tauri's identifier
   matches the registered app ID and its app version has a positive major.
3. Add `.plugin(tauri_plugin_tukagu::init())` to your Tauri builder.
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
[Agent integration guide](AGENTS.md)
