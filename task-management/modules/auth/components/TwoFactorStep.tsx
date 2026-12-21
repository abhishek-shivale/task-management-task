"use client";

import type * as React from "react";
import { ArrowLeftIcon, KeyRoundIcon, MailSearchIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import type { TwoFactorStepProps } from "../types";

export function TwoFactorStep({
  email,
  challenge,
  code,
  codeError,
  latestDevEmail,
  isVerifying,
  isFetchingDevCode,
  onCodeChange,
  onVerify,
  onFetchLatestDevCode,
  onBack,
}: TwoFactorStepProps) {
  const expiryMinutes = Math.max(
    1,
    Math.ceil(challenge.expires_in_seconds / 60),
  );

  const handleSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    onVerify();
  };

  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h2 className="text-lg font-semibold tracking-tight">
          Verify 2FA code
        </h2>
        <p className="text-sm text-muted-foreground">
          {challenge.message} Enter the 6-digit code sent to{" "}
          <span className="font-medium text-foreground">{email}</span>. Expires
          in {expiryMinutes} minutes.
        </p>
      </div>

      <dl className="grid gap-2 rounded-lg border bg-muted p-4 text-xs sm:grid-cols-2">
        <div className="space-y-0.5">
          <dt className="text-muted-foreground">Challenge ID</dt>
          <dd className="break-all font-mono text-foreground">
            {challenge.login_challenge_id}
          </dd>
        </div>
        <div className="space-y-0.5">
          <dt className="text-muted-foreground">Expiry window</dt>
          <dd className="font-medium text-foreground">
            {challenge.expires_in_seconds}s ({expiryMinutes} min)
          </dd>
        </div>
      </dl>

      <form onSubmit={handleSubmit} className="space-y-4" noValidate>
        <Field
          label="6-digit verification code"
          description="Check Mailpit at http://localhost:8025 or fetch the latest dev email log below."
          error={codeError}
          required
        >
          <Input
            type="text"
            name="verification_code"
            inputMode="numeric"
            autoComplete="one-time-code"
            maxLength={6}
            value={code}
            onChange={(event) => onCodeChange(event.target.value)}
            disabled={isVerifying}
            className="font-mono tracking-widest"
          />
        </Field>

        <div className="flex flex-wrap items-center gap-3">
          <Button type="submit" loading={isVerifying}>
            <KeyRoundIcon aria-hidden="true" />
            Verify 2FA
          </Button>
          <Button
            variant="outline"
            loading={isFetchingDevCode}
            disabled={isVerifying}
            onClick={onFetchLatestDevCode}
          >
            <MailSearchIcon aria-hidden="true" />
            Fetch Latest Dev Code
          </Button>
          <Button
            variant="ghost"
            disabled={isVerifying || isFetchingDevCode}
            onClick={onBack}
          >
            <ArrowLeftIcon aria-hidden="true" />
            Back
          </Button>
        </div>
      </form>

      {latestDevEmail && (
        <div
          role="status"
          aria-live="polite"
          className="space-y-1 rounded-lg border bg-accent p-4 text-sm text-accent-foreground"
        >
          <p className="font-medium">
            Dev email captured ({latestDevEmail.provider})
          </p>
          <p className="text-xs text-muted-foreground">
            {latestDevEmail.subject} — {latestDevEmail.recipient_email}
          </p>
          <p className="font-mono text-base font-semibold tracking-widest">
            {latestDevEmail.verification_code}
          </p>
        </div>
      )}
    </div>
  );
}
