"use client";

import { AsyncState } from "@/components/ui/async-state";
import type { SeedResultsCardProps } from "../types";
import { SeedLoadingSkeleton } from "./SeedLoadingSkeleton";
import { SeededUserRow } from "./SeededUserRow";

export function SeedResultsCard({
  users,
  message,
  summary,
  isLoading,
  error,
  hasSeeded,
  onRetry,
}: SeedResultsCardProps) {
  return (
    <section
      aria-labelledby="seed-results-heading"
      className="rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
    >
      <div className="mb-4 flex flex-wrap items-center justify-between gap-2">
        <h2
          id="seed-results-heading"
          className="text-lg font-semibold tracking-tight"
        >
          Seed result
        </h2>
        {hasSeeded && !isLoading && !error && (
          <div className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
            <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium">
              {summary.total} total
            </span>
            <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium">
              {summary.created} created
            </span>
            <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium">
              {summary.existing} existing
            </span>
          </div>
        )}
      </div>

      <AsyncState
        loading={isLoading}
        error={error}
        data={hasSeeded ? users : []}
        onRetry={onRetry}
        label="seeded users"
        loadingFallback={<SeedLoadingSkeleton />}
        empty={{
          title: "No users seeded yet",
          description:
            "Select Seed users above to run POST /seed/users and inspect the returned Admin and James Bond accounts.",
        }}
      >
        {(seededUsers) => (
          <div className="space-y-4">
            {message && (
              <p
                role="status"
                aria-live="polite"
                className="rounded-lg border bg-muted px-4 py-3 text-sm text-foreground"
              >
                {message}
              </p>
            )}
            <ul className="divide-y rounded-lg border">
              {seededUsers.map((user) => (
                <SeededUserRow key={user.id} user={user} />
              ))}
            </ul>
          </div>
        )}
      </AsyncState>
    </section>
  );
}
