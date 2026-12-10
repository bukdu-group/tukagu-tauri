import { invoke } from "@tauri-apps/api/core";

export const EULA_STATE_EVENT = "tukagu://eula-state";

export type EulaState = {
  accepted: boolean;
  eula_version: string;
  eula_change_summary: string;
  eula_hash: string;
  eula_text: string;
  app_name: string;
  company_name: string;
  accepted_at?: number | null;
};

export async function getEulaStatus(): Promise<EulaState> {
  return (await invoke("plugin:tukagu|eula_status")) as EulaState;
}

export async function acceptEula(): Promise<EulaState> {
  return (await invoke("plugin:tukagu|eula_accept")) as EulaState;
}
