import { expect, test, mock } from "bun:test";

const requests = [];
mock.module("@tauri-apps/api/event", () => ({ listen: async () => () => {} }));
mock.module("@tauri-apps/api/core", () => ({
  invoke: async (command, args) => {
    if (args?.replacementToken === "held") {
      throw { code: "device_slot_occupied", message: "Occupied", retryable: true, details: { available_at: 1800000000 } };
    }
    requests.push([command, args]);
  },
}));
const sdk = await import("./index.ts");

test("expired or unlicensed snapshots cannot grant a feature", () => {
  const state = { is_licensed: true, feature_flags: ["Export"] };
  expect(sdk.hasLicenseFeature(state, "export")).toBe(true);
  expect(sdk.hasLicenseFeature({ ...state, offline_until: 1 }, "Export")).toBe(false);
  expect(sdk.hasLicenseFeature({ ...state, is_licensed: false }, "Export")).toBe(false);
});

test("activation and consent target the plugin with camelCase IPC arguments", async () => {
  await sdk.startLicenseActivationKey("user@example.invalid", "example");
  await sdk.confirmLicenseActivationReplacement("test-token");
  await sdk.confirmLicenseActivationReplacement("test-token", "second-device");
  await expect(sdk.confirmLicenseActivationReplacement("test-token", " ")).rejects.toThrow("Choose a device");
  await sdk.acceptEula();
  expect(requests).toEqual([
    ["plugin:tukagu|license_activate_key_start", { email: "user@example.invalid", activationKey: "example" }],
    ["plugin:tukagu|license_activate_key_confirm", { replacementToken: "test-token" }],
    ["plugin:tukagu|license_activate_key_confirm", { replacementToken: "test-token", deviceId: "second-device" }],
    ["plugin:tukagu|eula_accept", undefined],
  ]);
});

test("the webview can branch on structured failures without parsing a message", async () => {
  const failure = await sdk.confirmLicenseActivationReplacement("held", "laptop").catch(e => e);
  expect(failure).toBeInstanceOf(sdk.TukaguError);
  expect(failure.code).toBe("device_slot_occupied");
  expect(failure.retryable).toBe(true);
  expect(failure.details.available_at).toBe(1800000000);
  expect(String(failure)).toContain("Occupied");
  expect(sdk.TukaguError.from("legacy").code).toBe("operation_failed");
});
