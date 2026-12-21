import axios, {
  AxiosHeaders,
  type AxiosInstance,
  type AxiosResponse,
  type InternalAxiosRequestConfig,
} from "axios";
import type { TokenProvider } from "../../types/api.types.ts";
import { ApiError, extractBackendError, formatApiError } from "./api-error.ts";

const METHODS_WITH_JSON_BODY = new Set(["post", "put", "patch"]);

function ensureHeaders(config: InternalAxiosRequestConfig): AxiosHeaders {
  if (config.headers instanceof AxiosHeaders) {
    return config.headers;
  }
  return AxiosHeaders.from(config.headers);
}

export function attachRequestInterceptors(
  instance: AxiosInstance,
  getToken?: TokenProvider,
): void {
  instance.interceptors.request.use((config) => {
    const headers = ensureHeaders(config);

    if (!headers.has("Accept")) {
      headers.set("Accept", "application/json");
    }

    const token = getToken?.();
    if (typeof token === "string" && token.trim() && !headers.has("Authorization")) {
      headers.set("Authorization", `Bearer ${token.trim()}`);
    }

    const method = config.method?.toLowerCase() ?? "get";
    if (METHODS_WITH_JSON_BODY.has(method) && config.data == null) {
      config.data = {};
    }

    if (config.data !== undefined && !headers.has("Content-Type")) {
      headers.set("Content-Type", "application/json");
    }

    config.headers = headers;
    return config;
  });
}

function normalizeSuccessResponse(response: AxiosResponse): AxiosResponse {
  if (typeof response.data === "string") {
    const trimmed = response.data.trim();
    if (!trimmed) {
      response.data = undefined;
      return response;
    }
    try {
      response.data = JSON.parse(trimmed);
    } catch {
      throw new ApiError(
        response.status,
        "INVALID_RESPONSE",
        "Received an unexpected non-JSON response from the server.",
      );
    }
  }
  return response;
}

export function attachResponseInterceptors(instance: AxiosInstance): void {
  instance.interceptors.response.use(
    (response) => normalizeSuccessResponse(response),
    (error: unknown) => {
      if (error instanceof ApiError) {
        return Promise.reject(error);
      }

      if (axios.isAxiosError(error)) {
        if (error.response) {
          const { status, statusText, data } = error.response;
          const backendError = extractBackendError(data);
          if (backendError) {
            return Promise.reject(
              new ApiError(status, backendError.code, backendError.message),
            );
          }
          return Promise.reject(
            new ApiError(
              status,
              "REQUEST_FAILED",
              statusText
                ? `Request failed (${status} ${statusText}).`
                : `Request failed (${status}).`,
            ),
          );
        }

        return Promise.reject(
          new ApiError(
            0,
            "NETWORK_ERROR",
            "Unable to reach the server. Please verify the API is running and try again.",
          ),
        );
      }

      return Promise.reject(
        new ApiError(0, "REQUEST_FAILED", formatApiError(error)),
      );
    },
  );
}
