"use client";

import type * as React from "react";
import { LogInIcon, ShieldCheckIcon, UserIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import type { CredentialsStepProps } from "../types";
import {
  DEMO_ADMIN_EMAIL,
  DEMO_DEFAULT_PASSWORD,
  DEMO_STAFF_EMAIL,
} from "../utils/auth.utils";

export function CredentialsStep({
  email,
  password,
  errors,
  isLoading,
  onEmailChange,
  onPasswordChange,
  onFillDemo,
  onSubmit,
}: CredentialsStepProps) {
  const handleSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    onSubmit();
  };

  return (
    <div className="space-y-6">
      <div className="space-y-1">
        <h2 className="text-lg font-semibold tracking-tight">
          Sign in with 2FA
        </h2>
        <p className="text-sm text-muted-foreground">
          Step 1 calls{" "}
          <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">
            POST /auth/login
          </code>{" "}
          and sends a 6-digit verification code to email (captured locally by
          Mailpit and dev email logs).
        </p>
      </div>

      <form onSubmit={handleSubmit} className="space-y-4" noValidate>
        <Field label="Email" error={errors.email} required>
          <Input
            type="email"
            name="email"
            autoComplete="email"
            value={email}
            onChange={(event) => onEmailChange(event.target.value)}
            disabled={isLoading}
          />
        </Field>

        <Field label="Password" error={errors.password} required>
          <Input
            type="password"
            name="password"
            autoComplete="current-password"
            value={password}
            onChange={(event) => onPasswordChange(event.target.value)}
            disabled={isLoading}
          />
        </Field>

        <Button type="submit" loading={isLoading}>
          <LogInIcon aria-hidden="true" />
          Continue to 2FA
        </Button>
      </form>

      <div className="space-y-2 border-t pt-4">
        <p className="text-xs font-medium text-muted-foreground">
          Quick-fill seeded demo accounts (password:{" "}
          <code className="font-mono">{DEMO_DEFAULT_PASSWORD}</code>)
        </p>
        <div className="flex flex-wrap gap-2">
          <Button
            variant="outline"
            size="sm"
            disabled={isLoading}
            onClick={() => onFillDemo(DEMO_ADMIN_EMAIL)}
          >
            <ShieldCheckIcon aria-hidden="true" />
            Admin ({DEMO_ADMIN_EMAIL})
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={isLoading}
            onClick={() => onFillDemo(DEMO_STAFF_EMAIL)}
          >
            <UserIcon aria-hidden="true" />
            James Bond ({DEMO_STAFF_EMAIL})
          </Button>
        </div>
      </div>
    </div>
  );
}
