"use client";

import { AlertCircleIcon } from "lucide-react";

import { formatApiError } from "@/lib/http";
import { useLoginFlow } from "../hooks/useLoginFlow";
import { CredentialsStep } from "./CredentialsStep";
import { TwoFactorStep } from "./TwoFactorStep";

export function LoginPanel() {
  const {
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
  } = useLoginFlow();

  return (
    <section
      aria-label="Authentication"
      className="space-y-5 rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
    >
      {error && (
        <div
          role="alert"
          className="flex items-start gap-2.5 rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
        >
          <AlertCircleIcon
            className="mt-0.5 size-4 shrink-0"
            aria-hidden="true"
          />
          <p>{formatApiError(error)}</p>
        </div>
      )}

      {step === "two_factor" && challenge ? (
        <TwoFactorStep
          email={email.trim()}
          challenge={challenge}
          code={code}
          codeError={codeError}
          latestDevEmail={latestDevEmail}
          isVerifying={isVerifyingCode}
          isFetchingDevCode={isFetchingDevCode}
          onCodeChange={setCode}
          onVerify={() => void submitVerificationCode()}
          onFetchLatestDevCode={() => void loadLatestDevCode()}
          onBack={backToCredentials}
        />
      ) : (
        <CredentialsStep
          email={email}
          password={password}
          errors={credentialErrors}
          isLoading={isSubmittingCredentials}
          onEmailChange={setEmail}
          onPasswordChange={setPassword}
          onFillDemo={fillDemoAccount}
          onSubmit={() => void submitCredentials()}
        />
      )}
    </section>
  );
}
