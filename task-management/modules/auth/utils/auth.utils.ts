import type {
  CredentialValidationErrors,
  StoredAuthSession,
} from "../types";

export const AUTH_SESSION_STORAGE_KEY = "task_management_auth_session";
export const DEMO_ADMIN_EMAIL = "admin@example.com";
export const DEMO_STAFF_EMAIL = "jamesbond@example.com";
export const DEMO_DEFAULT_PASSWORD = "password123";

const EMAIL_PATTERN = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const OTP_CODE_PATTERN = /^\d{6}$/;

export function validateLoginCredentials(
  email: string,
  password: string,
): CredentialValidationErrors {
  const trimmedEmail = email.trim();
  const emailError = !trimmedEmail
    ? "Email is required."
    : !EMAIL_PATTERN.test(trimmedEmail)
      ? "Enter a valid email address."
      : null;

  const passwordError =
    password.length === 0 ? "Password is required." : null;

  return {
    email: emailError,
    password: passwordError,
  };
}

export function validateOtpCode(code: string): string | null {
  const trimmed = code.trim();
  if (!trimmed) return "Enter the 6-digit verification code.";
  if (!OTP_CODE_PATTERN.test(trimmed)) {
    return "Verification code must be exactly 6 digits.";
  }
  return null;
}

function getSessionStorage(): Storage | null {
  if (typeof window === "undefined") return null;
  try {
    return window.sessionStorage;
  } catch {
    return null;
  }
}

export function readStoredSession(): StoredAuthSession | null {
  const storage = getSessionStorage();
  if (!storage) return null;

  try {
    const raw = storage.getItem(AUTH_SESSION_STORAGE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<StoredAuthSession> | null;
    if (
      !parsed ||
      typeof parsed.token !== "string" ||
      !parsed.token.trim() ||
      !parsed.user ||
      typeof parsed.user.id !== "string" ||
      typeof parsed.user.email !== "string" ||
      typeof parsed.user.full_name !== "string" ||
      (parsed.user.role !== "admin" && parsed.user.role !== "staff")
    ) {
      return null;
    }
    return {
      token: parsed.token,
      user: parsed.user,
    };
  } catch {
    return null;
  }
}

export function writeStoredSession(session: StoredAuthSession): void {
  const storage = getSessionStorage();
  if (!storage) return;
  try {
    storage.setItem(AUTH_SESSION_STORAGE_KEY, JSON.stringify(session));
  } catch {
    // Ignore storage quota or private-mode errors safely.
  }
}

export function clearStoredSession(): void {
  const storage = getSessionStorage();
  if (!storage) return;
  try {
    storage.removeItem(AUTH_SESSION_STORAGE_KEY);
  } catch {
    // Ignore storage access errors safely.
  }
}
