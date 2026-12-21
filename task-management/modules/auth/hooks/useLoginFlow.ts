"use client";

import { useCallback, useState } from "react";
import { toast } from "@/components/ui/sonner";
import { ApiError, formatApiError } from "@/lib/http";
import {
  fetchLatestDevEmail,
  loginRequest,
  verifyTwoFactorRequest,
} from "../api/auth.api";
import type {
  CredentialValidationErrors,
  DevEmailLogResponse,
  LoginChallengeResponse,
  UseLoginFlowResult,
} from "../types";
import {
  DEMO_DEFAULT_PASSWORD,
  validateLoginCredentials,
  validateOtpCode,
} from "../utils/auth.utils";
import { useAuth } from "./useAuth";

const EMPTY_CREDENTIAL_ERRORS: CredentialValidationErrors = {
  email: null,
  password: null,
};

export function useLoginFlow(): UseLoginFlowResult {
  const { setSession } = useAuth();
  const [step, setStep] = useState<"credentials" | "two_factor">("credentials");
  const [email, setEmailState] = useState("");
  const [password, setPasswordState] = useState("");
  const [code, setCodeState] = useState("");
  const [credentialErrors, setCredentialErrors] =
    useState<CredentialValidationErrors>(EMPTY_CREDENTIAL_ERRORS);
  const [codeError, setCodeError] = useState<string | null>(null);
  const [challenge, setChallenge] = useState<LoginChallengeResponse | null>(
    null,
  );
  const [latestDevEmail, setLatestDevEmail] =
    useState<DevEmailLogResponse | null>(null);
  const [error, setError] = useState<ApiError | Error | null>(null);
  const [isSubmittingCredentials, setIsSubmittingCredentials] = useState(false);
  const [isVerifyingCode, setIsVerifyingCode] = useState(false);
  const [isFetchingDevCode, setIsFetchingDevCode] = useState(false);

  const setEmail = useCallback((value: string) => {
    setEmailState(value);
    setCredentialErrors((prev) =>
      prev.email ? { ...prev, email: null } : prev,
    );
  }, []);

  const setPassword = useCallback((value: string) => {
    setPasswordState(value);
    setCredentialErrors((prev) =>
      prev.password ? { ...prev, password: null } : prev,
    );
  }, []);

  const setCode = useCallback((value: string) => {
    setCodeState(value);
    setCodeError((prev) => (prev ? null : prev));
  }, []);

  const fillDemoAccount = useCallback((demoEmail: string) => {
    setEmailState(demoEmail);
    setPasswordState(DEMO_DEFAULT_PASSWORD);
    setCredentialErrors(EMPTY_CREDENTIAL_ERRORS);
    setError(null);
  }, []);

  const submitCredentials = useCallback(async () => {
    const errors = validateLoginCredentials(email, password);
    setCredentialErrors(errors);
    if (errors.email || errors.password) return;

    setIsSubmittingCredentials(true);
    setError(null);
    setLatestDevEmail(null);
    setCodeState("");
    setCodeError(null);

    try {
      const response = await loginRequest({
        email: email.trim(),
        password,
      });
      setChallenge(response);
      setStep("two_factor");
      toast.success(response.message || "Verification code sent.");
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Unable to sign in."));
      setError(normalized);
      toast.error(formatApiError(normalized, "Unable to sign in."));
    } finally {
      setIsSubmittingCredentials(false);
    }
  }, [email, password]);

  const loadLatestDevCode = useCallback(async () => {
    setIsFetchingDevCode(true);
    setError(null);

    try {
      const log = await fetchLatestDevEmail(email.trim() || undefined);
      setLatestDevEmail(log);
      setCodeState(log.verification_code);
      setCodeError(null);
      toast.success("Loaded latest dev verification code.");
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Unable to fetch latest dev code."));
      setError(normalized);
      toast.error(
        formatApiError(normalized, "Unable to fetch latest dev code."),
      );
    } finally {
      setIsFetchingDevCode(false);
    }
  }, [email]);

  const submitVerificationCode = useCallback(async () => {
    if (!challenge) return;
    const validationError = validateOtpCode(code);
    setCodeError(validationError);
    if (validationError) return;

    setIsVerifyingCode(true);
    setError(null);

    try {
      const session = await verifyTwoFactorRequest({
        login_challenge_id: challenge.login_challenge_id,
        code: code.trim(),
      });
      setSession(session);
      toast.success(`Signed in as ${session.user.email}.`);
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Invalid verification code."));
      setError(normalized);
      toast.error(formatApiError(normalized, "Invalid verification code."));
    } finally {
      setIsVerifyingCode(false);
    }
  }, [challenge, code, setSession]);

  const backToCredentials = useCallback(() => {
    setStep("credentials");
    setChallenge(null);
    setLatestDevEmail(null);
    setCodeState("");
    setCodeError(null);
    setError(null);
  }, []);

  return {
    step,
    email,
    password,
    code,
    credentialErrors,
    codeError,
    challenge,
    latestDevEmail,
    error,
    isSubmittingCredentials,
    isVerifyingCode,
    isFetchingDevCode,
    setEmail,
    setPassword,
    setCode,
    fillDemoAccount,
    submitCredentials,
    submitVerificationCode,
    loadLatestDevCode,
    backToCredentials,
  };
}
