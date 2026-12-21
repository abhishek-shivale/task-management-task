import assert from "node:assert/strict";
import { afterEach, describe, it } from "node:test";
import { AxiosError, AxiosHeaders, type AxiosAdapter } from "axios";
import {
  ApiError,
  createApiClient,
  formatApiError,
  getApiBaseUrl,
  registerTokenProvider,
} from "./index.ts";

const originalApiUrl = process.env.NEXT_PUBLIC_API_URL;

afterEach(() => {
  registerTokenProvider(null);
  if (originalApiUrl === undefined) {
    delete process.env.NEXT_PUBLIC_API_URL;
  } else {
    process.env.NEXT_PUBLIC_API_URL = originalApiUrl;
  }
});

describe("lib/http", () => {
  it("uses localhost:8080 by default and strips trailing slashes", () => {
    delete process.env.NEXT_PUBLIC_API_URL;
    assert.equal(getApiBaseUrl(), "http://localhost:8080");

    process.env.NEXT_PUBLIC_API_URL = "http://api.example.com///";
    assert.equal(getApiBaseUrl(), "http://api.example.com");
  });

  it("injects Authorization bearer header when a token provider returns a token", async () => {
    let seenAuth: string | undefined;
    let seenAccept: string | undefined;
    let seenContentType: string | undefined;
    let seenData: unknown;

    const adapter: AxiosAdapter = async (config) => {
      const headers = AxiosHeaders.from(config.headers);
      seenAuth = String(headers.get("Authorization") ?? "");
      seenAccept = String(headers.get("Accept") ?? "");
      seenContentType = String(headers.get("Content-Type") ?? "");
      seenData = config.data;
      return {
        data: { ok: true },
        status: 200,
        statusText: "OK",
        headers: {},
        config,
      };
    };

    registerTokenProvider(() => "secret-token-123");
    const client = createApiClient({ adapter });
    const response = await client.post("/seed/users");

    assert.deepEqual(response.data, { ok: true });
    assert.equal(seenAuth, "Bearer secret-token-123");
    assert.equal(seenAccept, "application/json");
    assert.equal(seenContentType, "application/json");
    assert.equal(seenData, "{}");
  });

  it("omits Authorization header when token provider returns null", async () => {
    let hasAuth = false;

    const adapter: AxiosAdapter = async (config) => {
      const headers = AxiosHeaders.from(config.headers);
      hasAuth = headers.has("Authorization");
      return {
        data: { ok: true },
        status: 200,
        statusText: "OK",
        headers: {},
        config,
      };
    };

    registerTokenProvider(() => null);
    const client = createApiClient({ adapter });
    await client.post("/seed/users", {});

    assert.equal(hasAuth, false);
  });

  it("parses JSON string payloads in post-response interceptor on 201", async () => {
    const adapter: AxiosAdapter = async (config) => ({
      data: JSON.stringify({ message: "Seeded", users: [] }),
      status: 201,
      statusText: "Created",
      headers: { "Content-Type": "application/json" },
      config,
    });

    const client = createApiClient({ adapter });
    const response = await client.post("/seed/users", {});

    assert.equal(response.status, 201);
    assert.deepEqual(response.data, { message: "Seeded", users: [] });
  });

  it("extracts backend AppError (422 VALIDATION_ERROR) into ApiError", async () => {
    const adapter: AxiosAdapter = async (config) => {
      throw new AxiosError(
        "Request failed with status code 422",
        "ERR_BAD_REQUEST",
        config,
        null,
        {
          data: {
            error: {
              code: "VALIDATION_ERROR",
              message: "Password must be between 8 and 128 characters",
            },
          },
          status: 422,
          statusText: "Unprocessable Entity",
          headers: {},
          config,
        },
      );
    };

    const client = createApiClient({ adapter });

    await assert.rejects(
      () => client.post("/seed/users", { default_password: "short" }),
      (error: unknown) => {
        assert.ok(error instanceof ApiError);
        assert.equal(error.status, 422);
        assert.equal(error.code, "VALIDATION_ERROR");
        assert.equal(
          error.message,
          "Password must be between 8 and 128 characters",
        );
        return true;
      },
    );
  });

  it("falls back to REQUEST_FAILED when error body is non-JSON", async () => {
    const adapter: AxiosAdapter = async (config) => {
      throw new AxiosError(
        "Request failed with status code 502",
        "ERR_BAD_RESPONSE",
        config,
        null,
        {
          data: "<html>502 Bad Gateway</html>",
          status: 502,
          statusText: "Bad Gateway",
          headers: {},
          config,
        },
      );
    };

    const client = createApiClient({ adapter });

    await assert.rejects(
      () => client.post("/seed/users", {}),
      (error: unknown) => {
        assert.ok(error instanceof ApiError);
        assert.equal(error.status, 502);
        assert.equal(error.code, "REQUEST_FAILED");
        assert.equal(error.message, "Request failed (502 Bad Gateway).");
        return true;
      },
    );
  });

  it("falls back to NETWORK_ERROR when no HTTP response is received", async () => {
    const adapter: AxiosAdapter = async (config) => {
      throw new AxiosError("Network Error", "ERR_NETWORK", config);
    };

    const client = createApiClient({ adapter });

    await assert.rejects(
      () => client.post("/seed/users", {}),
      (error: unknown) => {
        assert.ok(error instanceof ApiError);
        assert.equal(error.status, 0);
        assert.equal(error.code, "NETWORK_ERROR");
        assert.match(error.message, /Unable to reach the server/);
        return true;
      },
    );
  });

  it("formats ApiError, generic Error, and unknown values", () => {
    assert.equal(
      formatApiError(new ApiError(422, "VALIDATION_ERROR", "Bad input")),
      "Bad input",
    );
    assert.equal(formatApiError(new Error("Boom")), "Boom");
    assert.equal(formatApiError(null), "Something went wrong. Please try again.");
    assert.equal(formatApiError({}, "Custom fallback"), "Custom fallback");
  });
});
