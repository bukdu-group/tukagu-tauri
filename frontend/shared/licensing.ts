import { invoke, TukaguError } from "./ipc";
import { listen } from "@tauri-apps/api/event";

export const LICENSE_STATE_EVENT = "tukagu://license-state";

export type LicenseState = {
  is_licensed: boolean;
  license_code?: string | null;
  license_status?: string | null;
  heartbeat_frequency?: number;
  next_check_at?: number | null;
  offline_until?: number | null;
  feature_flags?: string[];
  protocol?: "v1" | "v2" | string;
  public_tenant_id?: string | null;
  network_minimum_version?: number;
  minimum_license_version?: number;
};

export type LicenseGateState = LicenseState;

export type LicenseControl = {
  app_id: string;
  license_control_type: "sso" | "activation_key";
};

export type ReplacementDevice = {
  id: string;
  name?: string | null;
  last_seen_at?: string | null;
  /** End of this device's offline access in Unix seconds, if known. */
  offline_until?: number | null;
};

export type LicenseActivationResult = {
  devices?: ReplacementDevice[];
  status: "approved" | "replacement_required" | string;
  state?: LicenseState | null;
  message?: string | null;
  replacement_token?: string | null;
  current_device_name?: string | null;
  current_device_last_seen_at?: string | null;
};

export type LatestDownloadInfo = {
  app_id: string;
  os: string;
  version: string;
  url: string;
};

export async function getLicenseCached(): Promise<LicenseState> {
  return (await invoke("plugin:tukagu|license_cached")) as LicenseState;
}

export async function loadLicense(): Promise<LicenseState> {
  return (await invoke("plugin:tukagu|license_load")) as LicenseState;
}

export async function startLicenseLogin(): Promise<LicenseActivationResult> {
  return (await invoke("plugin:tukagu|license_start_login")) as LicenseActivationResult;
}

export async function resolveLicenseControl(): Promise<LicenseControl> {
  return (await invoke("plugin:tukagu|license_control")) as LicenseControl;
}

export async function getLatestDownloadInfo(
  os: string,
): Promise<LatestDownloadInfo> {
  return (await invoke("plugin:tukagu|license_latest_download_info", {
    os,
  })) as LatestDownloadInfo;
}

export async function startLicenseActivationKey(
  email: string,
  activationKey: string,
): Promise<LicenseActivationResult> {
  return (await invoke("plugin:tukagu|license_activate_key_start", {
    email,
    activationKey,
  })) as LicenseActivationResult;
}

export async function confirmLicenseActivationReplacement(
  replacementToken: string,
  deviceId?: string,
): Promise<LicenseActivationResult> {
  if (deviceId !== undefined && !deviceId.trim()) throw new TukaguError("invalid_device", "Choose a device to replace.");
  return await invoke<LicenseActivationResult>(
    "plugin:tukagu|license_activate_key_confirm",
    deviceId === undefined ? { replacementToken } : { replacementToken, deviceId },
  );
}

export async function deactivateLicense(): Promise<LicenseState> {
  return (await invoke("plugin:tukagu|license_deactivate")) as LicenseState;
}

export async function sendLicenseHeartbeat(): Promise<void> {
  await invoke("plugin:tukagu|license_heartbeat");
}

export async function onLicenseState(
  handler: (state: LicenseState) => void,
): Promise<() => void> {
  return await listen<LicenseState>(LICENSE_STATE_EVENT, (event) => {
    handler(event.payload);
  });
}

export function isLicenseActive(state: LicenseState | null | undefined): boolean {
  return Boolean(state?.is_licensed && (state.offline_until == null || Math.floor(Date.now() / 1000) <= state.offline_until));
}

export function hasLicenseFeature(
  state: LicenseState | null | undefined,
  featureFlag: string,
): boolean {
  if (!state || !isLicenseActive(state)) {
    return false;
  }
  return (state.feature_flags ?? []).some(
    (flag) => flag.toLowerCase() === featureFlag.toLowerCase(),
  );
}
