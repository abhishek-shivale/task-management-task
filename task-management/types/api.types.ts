/**
 * Structured error detail returned inside the backend AppError envelope.
 * Used by HTTP interceptors to expose consistent machine codes and user messages.
 */
export interface ApiErrorBody {
  code?: unknown;
  message?: unknown;
}

/**
 * Top-level error response envelope returned by the backend API.
 * Mirrors the server shape `{ error: { code, message } }`.
 */
export interface BackendErrorPayload {
  error?: ApiErrorBody;
}

/**
 * Returns the active bearer access token, or null/undefined when unauthenticated.
 * Registered with the HTTP layer so request interceptors attach auth headers dynamically.
 */
export type TokenProvider = () => string | null | undefined;

/**
 * Optional configuration overrides accepted by `createApiClient()`.
 * Allows callers and tests to customize base URL, timeout, token lookup, or adapter.
 */
export interface ApiClientConfig {
  baseURL?: string;
  timeout?: number;
  getToken?: TokenProvider;
  adapter?: import("axios").AxiosAdapter;
}
