import type * as React from "react";
import type { ApiError } from "@/lib/http";
import type { BaseUser } from "@/types";

/**
 * Request body sent to `POST /auth/login` to start a 2FA challenge.
 * Never returns a JWT directly; callers proceed to `POST /auth/verify-2fa`.
 */
export interface LoginRequest {
  email: string;
  password: string;
}

/**
 * Response returned by `POST /auth/login` after validating credentials.
 * Supplies the challenge ID and expiry window needed for 2FA verification.
 */
export interface LoginChallengeResponse {
  login_challenge_id: string;
  expires_in_seconds: number;
  message: string;
}

/**
 * Request body sent to `POST /auth/verify-2fa` to exchange an OTP for a JWT.
 * Pairs the active `login_challenge_id` with the 6-digit email verification code.
 */
export interface VerifyTwoFactorRequest {
  login_challenge_id: string;
  code: string;
}

/**
 * Authenticated session response returned by `POST /auth/verify-2fa`.
 * Contains the Bearer JWT, expiration seconds, and authenticated user profile.
 */
export interface VerifyTwoFactorResponse {
  access_token: string;
  token_type: "Bearer";
  expires_in_seconds: number;
  user: BaseUser;
}

/**
 * Latest captured verification email entry returned by `GET /dev/email-logs/latest`.
 * Used strictly in local development to inspect the generated 2FA code.
 */
export interface DevEmailLogResponse {
  challenge_id: string;
  recipient_email: string;
  subject: string;
  verification_code: string;
  provider: string;
  expires_at: string;
  created_at: string;
}

/**
 * Persisted authentication session payload stored in `sessionStorage`.
 * Holds the active JWT and user profile across page reloads in the same tab.
 */
export interface StoredAuthSession {
  token: string;
  user: BaseUser;
}

/**
 * Validation errors keyed by credential field for Step 1 login validation.
 * Both values are null when the corresponding input satisfies backend rules.
 */
export interface CredentialValidationErrors {
  email: string | null;
  password: string | null;
}

/**
 * Public context value exposed by `AuthProvider` and consumed via `useAuth`.
 * Coordinates JWT storage, Axios token registration, and sign-out cleanup.
 */
export interface AuthContextValue {
  token: string | null;
  user: BaseUser | null;
  isAuthenticated: boolean;
  isHydrated: boolean;
  setSession: (authResponse: VerifyTwoFactorResponse) => void;
  logout: () => void;
}

/**
 * Props accepted by the root `AuthProvider` client component.
 * Wraps the application tree with shared authentication state.
 */
export interface AuthProviderProps {
  children: React.ReactNode;
}

/**
 * State and actions returned by the `useLoginFlow` custom hook.
 * Orchestrates Step 1 credentials, Step 2 OTP verification, and dev code lookup.
 */
export interface UseLoginFlowResult {
  step: "credentials" | "two_factor";
  email: string;
  password: string;
  code: string;
  credentialErrors: CredentialValidationErrors;
  codeError: string | null;
  challenge: LoginChallengeResponse | null;
  latestDevEmail: DevEmailLogResponse | null;
  error: ApiError | Error | null;
  isSubmittingCredentials: boolean;
  isVerifyingCode: boolean;
  isFetchingDevCode: boolean;
  setEmail: (value: string) => void;
  setPassword: (value: string) => void;
  setCode: (value: string) => void;
  fillDemoAccount: (email: string) => void;
  submitCredentials: () => Promise<void>;
  submitVerificationCode: () => Promise<void>;
  loadLatestDevCode: () => Promise<void>;
  backToCredentials: () => void;
}

/**
 * Props for `CredentialsStep`, rendering the email/password login form.
 * Includes callbacks for demo quick-fill buttons and Step 1 submission.
 */
export interface CredentialsStepProps {
  email: string;
  password: string;
  errors: CredentialValidationErrors;
  isLoading: boolean;
  onEmailChange: (value: string) => void;
  onPasswordChange: (value: string) => void;
  onFillDemo: (email: string) => void;
  onSubmit: () => void;
}

/**
 * Props for `TwoFactorStep`, rendering the 6-digit OTP verification screen.
 * Surfaces challenge metadata, dev email code helper, and back navigation.
 */
export interface TwoFactorStepProps {
  email: string;
  challenge: LoginChallengeResponse;
  code: string;
  codeError: string | null;
  latestDevEmail: DevEmailLogResponse | null;
  isVerifying: boolean;
  isFetchingDevCode: boolean;
  onCodeChange: (value: string) => void;
  onVerify: () => void;
  onFetchLatestDevCode: () => void;
  onBack: () => void;
}
