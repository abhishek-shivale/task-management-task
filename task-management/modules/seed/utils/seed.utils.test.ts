import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  DEFAULT_SEED_PASSWORD,
  MAX_SEED_PASSWORD_LENGTH,
  MIN_SEED_PASSWORD_LENGTH,
  buildSeedRequest,
  summarizeSeededUsers,
  validateOptionalPassword,
} from "./seed.utils.ts";

describe("modules/seed/utils", () => {
  it("accepts an empty password (optional field)", () => {
    assert.equal(validateOptionalPassword(""), null);
  });

  it("rejects passwords shorter than the minimum length", () => {
    const shortPassword = "a".repeat(MIN_SEED_PASSWORD_LENGTH - 1);
    assert.equal(
      validateOptionalPassword(shortPassword),
      `Password must be between ${MIN_SEED_PASSWORD_LENGTH} and ${MAX_SEED_PASSWORD_LENGTH} characters.`,
    );
  });

  it("rejects whitespace-only passwords", () => {
    assert.equal(
      validateOptionalPassword("        "),
      `Password must be between ${MIN_SEED_PASSWORD_LENGTH} and ${MAX_SEED_PASSWORD_LENGTH} characters.`,
    );
  });

  it("accepts boundary lengths and default password", () => {
    assert.equal(validateOptionalPassword(DEFAULT_SEED_PASSWORD), null);
    assert.equal(
      validateOptionalPassword("a".repeat(MIN_SEED_PASSWORD_LENGTH)),
      null,
    );
    assert.equal(
      validateOptionalPassword("a".repeat(MAX_SEED_PASSWORD_LENGTH)),
      null,
    );
  });

  it("rejects passwords longer than the maximum length", () => {
    const longPassword = "a".repeat(MAX_SEED_PASSWORD_LENGTH + 1);
    assert.equal(
      validateOptionalPassword(longPassword),
      `Password must be between ${MIN_SEED_PASSWORD_LENGTH} and ${MAX_SEED_PASSWORD_LENGTH} characters.`,
    );
  });

  it("builds an empty payload when password is omitted", () => {
    assert.deepEqual(buildSeedRequest(""), {});
  });

  it("builds a payload containing default_password when provided", () => {
    assert.deepEqual(buildSeedRequest("custom-pass-1"), {
      default_password: "custom-pass-1",
    });
  });

  it("summarizes created and existing seeded users", () => {
    assert.deepEqual(
      summarizeSeededUsers([
        {
          id: "1",
          full_name: "Admin",
          email: "admin@example.com",
          role: "admin",
          created: true,
        },
        {
          id: "2",
          full_name: "James Bond",
          email: "james@example.com",
          role: "staff",
          created: false,
        },
      ]),
      { total: 2, created: 1, existing: 1 },
    );
  });
});
