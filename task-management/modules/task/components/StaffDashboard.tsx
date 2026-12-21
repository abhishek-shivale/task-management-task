"use client";

import { RefreshCwIcon } from "lucide-react";

import { AsyncState } from "@/components/ui/async-state";
import { Button } from "@/components/ui/button";
import { useMyTasks } from "../hooks/useMyTasks";
import { ForbiddenActionCard } from "./ForbiddenActionCard";
import { MyTaskRow } from "./MyTaskRow";

export function StaffDashboard() {
  const {
    data,
    isLoading,
    isRefreshing,
    error,
    forbiddenError,
    isAttemptingForbidden,
    reload,
    attemptForbiddenCreateTask,
  } = useMyTasks();

  const cacheHit = data?.cache.hit ?? false;

  return (
    <div className="space-y-6">
      <section
        aria-labelledby="my-tasks-heading"
        className="space-y-4 rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="space-y-1">
            <h2
              id="my-tasks-heading"
              className="text-lg font-semibold tracking-tight"
            >
              My assigned tasks
            </h2>
            {data && (
              <div className="flex flex-wrap items-center gap-2 text-xs">
                <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium text-muted-foreground">
                  {data.summary.total_assigned_tasks} assigned
                </span>
                <span
                  data-cache-hit={cacheHit ? "true" : "false"}
                  className={
                    cacheHit
                      ? "rounded-full bg-primary px-2.5 py-0.5 font-medium text-primary-foreground"
                      : "rounded-full border bg-secondary px-2.5 py-0.5 font-medium text-secondary-foreground"
                  }
                >
                  {cacheHit ? "Cache: HIT" : "Cache: MISS"}
                </span>
              </div>
            )}
          </div>

          <Button
            variant="outline"
            size="sm"
            loading={isRefreshing}
            disabled={isLoading}
            onClick={() => void reload()}
          >
            <RefreshCwIcon aria-hidden="true" />
            Refresh My Tasks
          </Button>
        </div>

        <AsyncState
          loading={isLoading}
          error={error}
          data={data?.tasks}
          onRetry={() => void reload()}
          label="assigned tasks"
          empty={{
            title: "No tasks assigned yet",
            description:
              "Ask an admin to assign tasks to your account, then select Refresh My Tasks.",
          }}
        >
          {(tasks) => (
            <ul className="divide-y rounded-lg border">
              {tasks.map((task) => (
                <MyTaskRow key={task.id} task={task} />
              ))}
            </ul>
          )}
        </AsyncState>
      </section>

      <ForbiddenActionCard
        isAttempting={isAttemptingForbidden}
        error={forbiddenError}
        onAttempt={() => void attemptForbiddenCreateTask()}
      />
    </div>
  );
}
