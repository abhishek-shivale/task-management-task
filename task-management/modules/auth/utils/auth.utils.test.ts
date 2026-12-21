import assert from "node:assert/strict";
import { afterEach, describe, it } from "node:test";
import {
  AUTH_SESSION_STORAGE_KEY,
  clearStoredSession,
  readStoredSession,
  validateLoginCredentials,
  validateOtpCode,
  writeStoredSession,
} from "./auth.utils.ts";

const originalWindow = globalThis.window;

function installMockSessionStorage() {
  const store = new Map<string, string>();
  const mockStorage = {
    getItem: (key: string) => store.get(key) ?? null,
    setItem: (key: string, value: string) => {
      store.set(key, value);
    },
    removeItem: (key: string) => {
      store.delete(key);
    },
    clear: () => {
      store.clear();
    },
    key: (index: number) => Array.from(store.keys())[index] ?? null,
    get length() {
      return store.size;
    },
  } as Storage;

  Object.defineProperty(globalThis, "window", {
    configurable: true,
    value: { sessionStorage: mockStorage },
  });

  return store;
}

afterEach(() => {
  if (originalWindow === undefined) {
    Reflect.deleteProperty(globalThis, "window");
  } else {
    Object.defineProperty(globalThis, "window", {
      configurable: true,
      value: originalWindow,
    });
  }
});

describe("modules/auth/utils", () => {
  it("validates login email and password fields", () => {
    assert.deepEqual(validateLoginCredentials("", ""), {
      email: "Email is required.",
      password: "Password is required.",
    });
    assert.deepEqual(validateLoginCredentials("invalid-email", "password123"), {
      email: "Enter a valid email address.",
      password: null,
    });
    assert.deepEqual(
      validateLoginCredentials("admin@example.com", "password123"),
      { email: null, password: null },
    );
  });

  it("validates 6-digit OTP verification codes", () => {
    assert.equal(
      validateOtpCode(""),
      "Enter the 6-digit verification code.",
    );
    assert.equal(
      validateOtpCode("12345"),
      "Verification code must be exactly 6 digits.",
    );
    assert.equal(
      validateOtpCode("12345a"),
      "Verification code must be exactly 6 digits.",
    );
    assert.equal(validateOtpCode(" 482910 "), null);
  });

  it("returns null when reading session without window", () => {
    Reflect.deleteProperty(globalThis, "window");
    assert.equal(readStoredSession(), null);
  });

  it("writes, reads, and clears sessionStorage safely", () => {
    const store = installMockSessionStorage();
    const session = {
      token: "jwt-token-abc",
      user: {
        id: "user-1",
        full_name: "Admin",
        email: "admin@example.com",
        role: "admin" as const,
      },
    };

    writeStoredSession(session);
    assert.ok(store.has(AUTH_SESSION_STORAGE_KEY));
    assert.deepEqual(readStoredSession(), session);

    clearStoredSession();
    assert.equal(readStoredSession(), null);
  });

  it("rejects malformed stored session JSON", () => {
    const store = installMockSessionStorage();
    store.set(AUTH_SESSION_STORAGE_KEY, "{not-json");
    assert.equal(readStoredSession(), null);

    store.set(
      AUTH_SESSION_STORAGE_KEY,
      JSON.stringify({ token: "abc", user: { id: "1", role: "owner" } }),
    );
    assert.equal(readStoredSession(), null);
  });
});
