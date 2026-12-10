# Tukagu for Svelte

Import `EulaGate` and `LicenseGate` from `@tukagu/tauri/svelte`. Mount
`EulaGate` around `LicenseGate` when the app has a EULA. The gates read their
initial state. `LicenseGate` subscribes before calling `loadLicense()`.

## Observing state from the host

| API or event | When to use it |
| --- | --- |
| `onLicenseState(handler)` from `@tukagu/tauri` | Receives a `LicenseState` directly when the native client publishes a load, activation, refresh, deactivation or expiry result. Returns a promise for the unsubscribe function. |
| `tukagu://license-state` | The same notification via Tauri's `listen<LicenseState>(LICENSE_STATE_EVENT, event => …)`. Read `event.payload`. Choose one license subscription per observer. |
| `tukagu://eula-state` | Use `listen<EulaState>(EULA_STATE_EVENT, event => …)`. The plugin broadcasts the accepted agreement after `acceptEula()` succeeds. Read `event.payload.accepted` and `event.payload.eula_version`. |

For example, a status display in a second window can subscribe and then read the
current snapshots. This example assumes the host configured a EULA and the main
window owns the initial license load.

```svelte
<script lang="ts">
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import {
    EULA_STATE_EVENT, getEulaStatus, getLicenseCached, onLicenseState,
    type EulaState, type LicenseState,
  } from "@tukagu/tauri";

  let license = $state<LicenseState | null>(null);
  let eula = $state<EulaState | null>(null);
  let error = $state("");

  onMount(() => {
    let active = true;
    const cleanup: Array<() => void> = [];
    function keep(stop: () => void) {
      if (active) cleanup.push(stop);
      else stop();
    }
    async function observe() {
      keep(await onLicenseState(state => { if (active) license = state; }));
      if (!active) return;
      keep(await listen<EulaState>(EULA_STATE_EVENT, event => {
        if (active) eula = event.payload;
      }));
      if (!active) return;
      const [initialLicense, initialEula] = await Promise.all([
        getLicenseCached(), getEulaStatus(),
      ]);
      if (active) {
        license ??= initialLicense;
        eula ??= initialEula;
      }
    }
    void observe().catch(reason => { if (active) error = String(reason); });
    return () => { active = false; cleanup.forEach(stop => stop()); };
  });
</script>

{#if error}<p role="alert">{error}</p>
{:else if license && eula}
  <p>{license.is_licensed ? "Licensed" : "Unlicensed"} · EULA {eula.accepted ? "accepted" : "pending"}</p>
{/if}
```

**Startup and splash screens.** Events have no replay. For a custom startup UI,
subscribe first, then call `getEulaStatus()` if terms are enabled. Show the
agreement if needed and call `acceptEula()` on explicit consent. Once accepted,
call `loadLicense()` and handle both its returned state and errors. A resolved
unlicensed result should reveal activation. A pending EULA should reveal the
agreement. A failed load should reveal an error with a retry action.
`getLicenseCached()` can return the initial unlicensed snapshot before the first
load completes. When using the built-in gates, let them own these initial calls.

Use the state events for host UI updates across trusted windows. Rust commands
that perform protected work should call `require_license()` or
`require_feature(...)` immediately before that work.
