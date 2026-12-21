import type {
  SeedUsersRequest,
  SeedUsersSummary,
  SeededUser,
} from "../types";

export const DEFAULT_SEED_PASSWORD = "password123";
export const MIN_SEED_PASSWORD_LENGTH = 8;
export const MAX_SEED_PASSWORD_LENGTH = 128;

export function validateOptionalPassword(password: string): string | null {
  if (password.length === 0) return null;
  if (
    [...password.trim()].length < MIN_SEED_PASSWORD_LENGTH ||
    [...password].length > MAX_SEED_PASSWORD_LENGTH
  ) {
    return `Password must be between ${MIN_SEED_PASSWORD_LENGTH} and ${MAX_SEED_PASSWORD_LENGTH} characters.`;
  }
  return null;
}

export function buildSeedRequest(password: string): SeedUsersRequest {
  if (password.length === 0) {
    return {};
  }
  return { default_password: password };
}

export function summarizeSeededUsers(users: SeededUser[]): SeedUsersSummary {
  let created = 0;
  for (const user of users) {
    if (user.created) created += 1;
  }
  return {
    total: users.length,
    created,
    existing: users.length - created,
  };
}
