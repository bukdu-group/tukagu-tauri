import { invoke as tauriInvoke } from "@tauri-apps/api/core";

export class TukaguError extends Error {
  readonly code: string;
  readonly retryable: boolean;
  readonly details?: { available_at?: number | null };

  constructor(code: string, message: string, retryable = false, details?: TukaguError["details"]) {
    super(message);
    this.code = code;
    this.retryable = retryable;
    this.details = details;
  }

  static from(cause: unknown): TukaguError {
    if (cause instanceof TukaguError) return cause;
    if (typeof cause !== "object" || !cause) {
      return new TukaguError("operation_failed", String(cause));
    }
    const { code, message, retryable, details } = cause as Record<string, unknown>;
    const deadline = details && typeof details === "object" && "available_at" in details
      ? details.available_at : undefined;
    return new TukaguError(
      typeof code === "string" ? code : "operation_failed",
      typeof message === "string" ? message : "Licensing request failed.",
      retryable === true,
      deadline === null || (typeof deadline === "number" && Number.isSafeInteger(deadline))
        ? { available_at: deadline } : undefined,
    );
  }
}

export async function invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await tauriInvoke<T>(command, args);
  } catch (cause) {
    throw TukaguError.from(cause);
  }
}
