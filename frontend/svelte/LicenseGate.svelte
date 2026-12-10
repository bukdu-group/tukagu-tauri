<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import {
    confirmLicenseActivationReplacement, isLicenseActive, loadLicense, onLicenseState,
    resolveLicenseControl, startLicenseActivationKey, startLicenseLogin,
    type LicenseActivationResult, type LicenseState,
  } from "../shared";

  let {
    appName = "App", logoSrc = "", purchaseUrl = "", welcomeTitle = "Welcome",
    activationPrompt = "Sign in to activate your license.", children,
  }: {
    appName?: string; logoSrc?: string; purchaseUrl?: string; welcomeTitle?: string;
    activationPrompt?: string;
    children: Snippet<[{ licenseStatus: string | null; isLicensed: boolean }]>;
  } = $props();

  let isLicensed = $state(false);
  let resolved = $state(false);
  let ready = $state(false);
  let busy = $state(false);
  let licenseStatus = $state<string | null>(null);
  let mode = $state<"sso" | "activation_key" | null>(null);
  let email = $state("");
  let key = $state("");
  let emailError = $state("");
  let keyError = $state("");
  let failure = $state("");
  let replacement = $state<LicenseActivationResult | null>(null);

  function apply(state: LicenseState) {
    resolved = true;
    isLicensed = isLicenseActive(state);
    licenseStatus = state.license_status ?? null;
    if (isLicensed) {
      failure = "";
      replacement = null;
      key = "";
    }
  }

  function message(error: unknown) {
    return error instanceof Error ? error.message : String(error);
  }

  async function refresh() {
    busy = true;
    failure = "";
    try {
      apply(await loadLicense());
      if (!isLicensed) mode = (await resolveLicenseControl()).license_control_type;
    } catch (error) {
      resolved = true;
      failure = message(error);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;
    async function setup() {
      try {
        unlisten = await onLicenseState((state) => {
          if (!mounted) return;
          apply(state);
          if (!isLicensed && !mode && !busy) void resolveControl();
        });
        if (!mounted) { unlisten(); return; }
        ready = true;
        await refresh();
      } catch (error) {
        resolved = true;
        failure = message(error);
      }
    }
    void setup();
    return () => { mounted = false; unlisten?.(); };
  });

  async function resolveControl() {
    try {
      mode = (await resolveLicenseControl()).license_control_type;
    } catch (error) { failure = message(error); }
  }

  function fieldFailure(text: string) {
    if (/invalid[ _-]activation[ _-]key|activation[ _-]key.*(invalid|required|mismatch)/i.test(text)) {
      keyError = "Check the activation key and its associated email.";
    } else if (/invalid[ _-]email|email.*(invalid|required|format)/i.test(text)) {
      emailError = "Enter the email associated with your license.";
    } else failure = text;
  }

  async function activate(event: SubmitEvent) {
    event.preventDefault();
    if (busy || !mode) return;
    failure = emailError = keyError = "";
    if (mode === "activation_key" && !replacement) {
      if (!/^[^\s@]+@[^\s@]+$/.test(email.trim())) emailError = "Enter a valid email.";
      if (!key.trim()) keyError = "Enter your activation key.";
      if (emailError || keyError) return;
    }
    busy = true;
    try {
      const result = replacement?.replacement_token
        ? await confirmLicenseActivationReplacement(replacement.replacement_token)
        : mode === "sso" ? await startLicenseLogin() : await startLicenseActivationKey(email.trim(), key.trim());
      if (result.status === "approved" && result.state) apply(result.state);
      else if (result.status === "replacement_required" && result.replacement_token) replacement = result;
      else fieldFailure(result.message || "Unable to activate your license.");
    } catch (error) {
      if (replacement || mode === "sso") failure = message(error);
      else fieldFailure(message(error));
    } finally { busy = false; }
  }
</script>

{#if resolved && ready && isLicensed}
  {@render children({ licenseStatus, isLicensed })}
{:else}
  <div class="surface" aria-busy={!resolved || busy}>
    {#if resolved}
      <form novalidate onsubmit={activate}>
        {#if logoSrc}<img src={logoSrc} alt={appName} />{/if}
        <h1>{welcomeTitle}</h1>
        {#if licenseStatus}<p>{licenseStatus}</p>{/if}
        {#if replacement}
          <p>{replacement.message || "Replace the active device to continue?"}</p>
          {#if replacement.current_device_name}<strong>{replacement.current_device_name}</strong>{/if}
          {#if replacement.current_device_last_seen_at}<p>Last seen {replacement.current_device_last_seen_at}</p>{/if}
          <button disabled={busy} type="submit">Deactivate and replace device</button>
          <button disabled={busy} type="button" class="secondary" onclick={() => { replacement = null; failure = ""; }}>Cancel</button>
        {:else if mode}
          {#if mode === "activation_key"}
            <label for="tukagu-email">Email</label>
            {#if emailError}<span id="tukagu-email-error" role="alert">{emailError}</span>{/if}
            <input id="tukagu-email" type="email" required autocomplete="email" bind:value={email}
              aria-invalid={!!emailError} aria-describedby={emailError ? "tukagu-email-error" : undefined}
              disabled={busy} oninput={() => { emailError = ""; }} />
            <label for="tukagu-key">Activation key</label>
            {#if keyError}<span id="tukagu-key-error" role="alert">{keyError}</span>{/if}
            <input id="tukagu-key" required autocomplete="off" spellcheck="false" bind:value={key}
              aria-invalid={!!keyError} aria-describedby={keyError ? "tukagu-key-error" : undefined}
              disabled={busy} oninput={() => { keyError = ""; }} />
          {:else}
            <p>{activationPrompt}</p>
          {/if}
          <button disabled={busy} type="submit">{busy ? "Working…" : mode === "sso" ? "Sign in via browser" : "Activate license"}</button>
        {/if}
        {#if failure}<p role="alert">{failure}</p>{/if}
        {#if ready && !busy && !replacement}
          <button class="secondary" type="button" onclick={refresh}>Check license again</button>
        {:else if !ready}
          <button type="button" onclick={() => location.reload()}>Retry</button>
        {/if}
        {#if purchaseUrl}<a href={purchaseUrl} target="_blank" rel="noopener noreferrer">Purchase a license</a>{/if}
      </form>
    {/if}
  </div>
{/if}

<style>
  .surface { display:grid; place-items:center; min-height:100dvh; color:CanvasText; background:Canvas; font:1rem/1.5 system-ui,sans-serif }
  form { display:grid; gap:.7rem; width:min(23rem,85vw); padding:2rem 0; margin:auto }
  h1,p { margin:0; text-align:center }
  img { width:5rem; margin:0 auto; border-radius:1rem }
  input,button { box-sizing:border-box; width:100%; font:inherit; padding:.65rem .9rem; border-radius:.5rem; border:1px solid GrayText }
  button { cursor:pointer; color:Canvas; background:CanvasText; font-weight:600 }
  button:disabled { opacity:.65; cursor:wait }
  button.secondary { background:transparent; color:CanvasText }
  a { margin:auto; color:LinkText }
  [role="alert"] { color:light-dark(#aa2233,#ff999f); overflow-wrap:anywhere }
  [aria-invalid="true"] { border-color:light-dark(#aa2233,#ff999f) }
</style>
