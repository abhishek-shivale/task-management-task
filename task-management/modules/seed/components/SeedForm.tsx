"use client";

import type * as React from "react";
import { DatabaseIcon, RotateCcwIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Field } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import type { SeedFormProps } from "../types";
import { DEFAULT_SEED_PASSWORD } from "../utils/seed.utils";

export function SeedForm({
  password,
  passwordError,
  isLoading,
  canReset,
  onPasswordChange,
  onSubmit,
  onReset,
}: SeedFormProps) {
  const handleSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    onSubmit();
  };

  return (
    <section
      aria-labelledby="seed-form-heading"
      className="rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
    >
      <div className="space-y-1">
        <h2
          id="seed-form-heading"
          className="text-lg font-semibold tracking-tight"
        >
          Seed default accounts
        </h2>
        <p className="text-sm text-muted-foreground">
          Calls{" "}
          <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">
            POST /seed/users
          </code>{" "}
          to idempotently create or verify the Admin and James Bond accounts.
        </p>
      </div>

      <form onSubmit={handleSubmit} className="mt-6 space-y-5" noValidate>
        <Field
          label="Default password (optional)"
          description={`Leave blank to use the backend default (${DEFAULT_SEED_PASSWORD}). If provided, use 8 to 128 characters.`}
          error={passwordError}
        >
          <Input
            type="password"
            name="default_password"
            autoComplete="new-password"
            value={password}
            onChange={(event) => onPasswordChange(event.target.value)}
            disabled={isLoading}
          />
        </Field>

        <div className="flex flex-wrap items-center gap-3">
          <Button type="submit" loading={isLoading}>
            <DatabaseIcon aria-hidden="true" />
            Seed users
          </Button>
          <Button variant="outline" onClick={onReset} disabled={!canReset}>
            <RotateCcwIcon aria-hidden="true" />
            Reset
          </Button>
        </div>
      </form>
    </section>
  );
}
