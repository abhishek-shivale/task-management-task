"use client";

import { ShieldAlertIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ApiError, formatApiError } from "@/lib/http";
import type { ForbiddenActionCardProps } from "../types";

export function ForbiddenActionCard({
  isAttempting,
  error,
  onAttempt,
}: ForbiddenActionCardProps) {
  const status = error instanceof ApiError ? error.status : null;
  const code = error instanceof ApiError ? error.code : null;

  return (
    <section
      aria-labelledby="rbac-check-heading"
      className="space-y-4 rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
    >
      <div className="space-y-1">
        <h2
          id="rbac-check-heading"
          className="text-lg font-semibold tracking-tight"
        >
          RBAC enforcement check
        </h2>
        <p className="text-sm text-muted-foreground">
          Staff accounts cannot create tasks. Triggering{" "}
          <code className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">
            POST /tasks
          </code>{" "}
          with your staff JWT should return HTTP 403 Forbidden.
        </p>
      </div>

      <Button
        variant="destructive"
        loading={isAttempting}
        onClick={onAttempt}
      >
        <ShieldAlertIcon aria-hidden="true" />
        Attempt Create Task (Expect 403)
      </Button>

      {error && (
        <div
          role="alert"
          className="space-y-1 rounded-lg border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
        >
          <p className="font-medium">
            {status ? `HTTP ${status}` : "Request blocked"}
            {code ? ` (${code})` : ""}
          </p>
          <p>{formatApiError(error)}</p>
        </div>
      )}
    </section>
  );
}
