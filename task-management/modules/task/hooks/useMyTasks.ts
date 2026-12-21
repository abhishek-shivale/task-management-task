"use client";

import { useCallback, useEffect, useState } from "react";
import { toast } from "@/components/ui/sonner";
import { ApiError, formatApiError } from "@/lib/http";
import { createTask, fetchMyTasks } from "../api/task.api";
import type { UseMyTasksResult, ViewMyTasksResponse } from "../types";

export function useMyTasks(): UseMyTasksResult {
  const [data, setData] = useState<ViewMyTasksResponse | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [error, setError] = useState<ApiError | Error | null>(null);
  const [forbiddenError, setForbiddenError] = useState<ApiError | Error | null>(
    null,
  );
  const [isAttemptingForbidden, setIsAttemptingForbidden] = useState(false);

  const reload = useCallback(async () => {
    setIsRefreshing(true);
    setError(null);
    try {
      const response = await fetchMyTasks();
      setData(response);
      toast.success(
        response.cache.hit
          ? "Loaded my tasks from cache (HIT)."
          : "Loaded my tasks from database (MISS).",
      );
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Failed to load your tasks."));
      setError(normalized);
      toast.error(formatApiError(normalized, "Failed to load your tasks."));
    } finally {
      setIsRefreshing(false);
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    let active = true;

    async function hydrate() {
      try {
        const response = await fetchMyTasks();
        if (!active) return;
        setData(response);
      } catch (err) {
        if (!active) return;
        const normalized =
          err instanceof Error
            ? err
            : new Error(formatApiError(err, "Failed to load your tasks."));
        setError(normalized);
      } finally {
        if (active) setIsLoading(false);
      }
    }

    void hydrate();
    return () => {
      active = false;
    };
  }, []);

  const attemptForbiddenCreateTask = useCallback(async () => {
    setIsAttemptingForbidden(true);
    setForbiddenError(null);
    try {
      await createTask({
        title: "Unauthorized staff task attempt",
        description:
          "Verifies the backend rejects staff task creation with HTTP 403.",
        priority: "low",
      });
      toast.warning("Unexpectedly allowed to create a task.");
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Action forbidden."));
      setForbiddenError(normalized);
      toast.error(formatApiError(normalized, "403 Forbidden"));
    } finally {
      setIsAttemptingForbidden(false);
    }
  }, []);

  return {
    data,
    isLoading,
    isRefreshing,
    error,
    forbiddenError,
    isAttemptingForbidden,
    reload,
    attemptForbiddenCreateTask,
  };
}
