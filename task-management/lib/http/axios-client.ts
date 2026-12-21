import axios, { type AxiosInstance } from "axios";
import type { ApiClientConfig, TokenProvider } from "../../types/api.types.ts";
import {
  attachRequestInterceptors,
  attachResponseInterceptors,
} from "./interceptors.ts";

const DEFAULT_API_BASE_URL = "http://localhost:8080";
const DEFAULT_TIMEOUT_MS = 15_000;

let activeTokenProvider: TokenProvider | null = null;

export function getApiBaseUrl(): string {
  const configured = process.env.NEXT_PUBLIC_API_URL ?? DEFAULT_API_BASE_URL;
  return configured.replace(/\/+$/, "");
}

export function registerTokenProvider(provider: TokenProvider | null): void {
  activeTokenProvider = provider;
}

export function createApiClient(options: ApiClientConfig = {}): AxiosInstance {
  const instance = axios.create({
    baseURL: options.baseURL
      ? options.baseURL.replace(/\/+$/, "")
      : getApiBaseUrl(),
    timeout: options.timeout ?? DEFAULT_TIMEOUT_MS,
    headers: {
      Accept: "application/json",
      "Content-Type": "application/json",
    },
    ...(options.adapter ? { adapter: options.adapter } : {}),
  });

  const tokenResolver: TokenProvider =
    options.getToken ?? (() => activeTokenProvider?.());

  attachRequestInterceptors(instance, tokenResolver);
  attachResponseInterceptors(instance);

  return instance;
}

export const httpClient = createApiClient();
