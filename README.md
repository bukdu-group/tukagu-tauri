# Tukagu for Tauri 2

Add licensing to a macOS or Windows desktop app. The Rust plugin handles the
native client and browser sign-in. Use the TypeScript API with your frontend,
or use the included Svelte 5 activation and EULA screens.

Give a coding agent the [integration guide](AGENTS.md) and this prompt.

> Integrate Tukagu in my Tauri app using the guide. Use the registered product
> configuration, guard paid Rust commands, add activation UI, verify the static
> SDK in CI and sign the final host executable in the release workflow.

## Quick start

Set `TUKAGU_REV` to the full commit SHA of a [Tukagu Tauri revision](https://github.com/bukdu-group/tukagu-tauri/commits/main/)
with a matching [native library](https://github.com/bukdu-group/tukagu-rust/releases).
Install both packages from that commit in your app root.

```sh
cargo add tauri-plugin-tukagu --manifest-path src-tauri/Cargo.toml \
  --git https://github.com/bukdu-group/tukagu-tauri.git --rev "${TUKAGU_REV}"
npm install "github:bukdu-group/tukagu-tauri#${TUKAGU_REV}" @tauri-apps/api@^2
```

1. Follow the [CLI guide](https://github.com/bukdu-group/tukagu-rust/blob/v0.4.0/cli/README.md)
   to install the pinned CLI and run `tukagu sdk` before building. Store the
   developer’s ML-DSA-65 public key in `src-tauri/tukagu-host.pub` and the
   issuer’s trusted ML-DSA-65 public key in `src-tauri/tukagu-root.pub`. Merge the [plugin configuration](config/tauri.conf.json.snippet)
   and [window permissions](config/capabilities.json) for trusted windows.
2. Set the HTTPS origin and public tenant ID. Check that Tauri's identifier
   matches the registered app ID and its app version has a positive major.
3. Add `.plugin(tauri_plugin_tukagu::init(include_str!("../tukagu-host.pub"), include_str!("../tukagu-root.pub")))` to your Tauri builder.
   To upgrade an existing v1 installation, use `init_with_migration(host_key,
   root_key, legacy_data_dir, terms)` with the previous absolute profile path
   and optional EULA. Allow a connection on first launch.
4. Sign the final installed executable and publish its manifest per the CLI
   guide before distributing. Each new build needs one online check.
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
