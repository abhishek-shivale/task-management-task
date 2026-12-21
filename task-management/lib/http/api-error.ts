import type { BackendErrorPayload } from "../../types/api.types.ts";

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
  }
}

function parseMaybeJson(data: unknown): unknown {
  if (typeof data !== "string") return data;
  if (!data.trim()) return null;
  try {
    return JSON.parse(data);
  } catch {
    return null;
  }
}

export function extractBackendError(
  data: unknown,
): { code: string; message: string } | null {
  const parsed = parseMaybeJson(data) as BackendErrorPayload | null;
  const code = parsed?.error?.code;
  const message = parsed?.error?.message;
  if (
    typeof code === "string" &&
    typeof message === "string" &&
    message.trim()
  ) {
    return { code, message };
  }
  return null;
}

export function formatApiError(
  error: unknown,
  fallback = "Something went wrong. Please try again.",
): string {
  if (error instanceof ApiError) return error.message;
  if (error instanceof Error && error.message.trim()) return error.message;
  return fallback;
}
