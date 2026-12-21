"use client";

import { useCallback, useState } from "react";
import { toast } from "@/components/ui/sonner";
import { ApiError, formatApiError } from "@/lib/http";
import { seedUsers as seedUsersRequest } from "../api/seed.api";
import type {
  SeedUsersRequest,
  SeedUsersResponse,
  SeededUser,
  UseSeedUsersResult,
} from "../types";

export function useSeedUsers(): UseSeedUsersResult {
  const [users, setUsers] = useState<SeededUser[]>([]);
  const [message, setMessage] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<ApiError | Error | null>(null);
  const [hasSeeded, setHasSeeded] = useState(false);

  const seedUsers = useCallback(
    async (payload: SeedUsersRequest = {}): Promise<SeedUsersResponse | null> => {
      setIsLoading(true);
      setError(null);

      try {
        const response = await seedUsersRequest(payload);
        setUsers(response.users);
        setMessage(response.message);
        setHasSeeded(true);
        toast.success(response.message || "Seed users completed.");
        return response;
      } catch (err) {
        const normalized =
          err instanceof Error
            ? err
            : new Error(formatApiError(err, "Failed to seed users."));
        setError(normalized);
        toast.error(formatApiError(normalized, "Failed to seed users."));
        return null;
      } finally {
        setIsLoading(false);
      }
    },
    [],
  );

  const reset = useCallback(() => {
    setUsers([]);
    setMessage(null);
    setError(null);
    setHasSeeded(false);
    setIsLoading(false);
  }, []);

  return {
    users,
    message,
    isLoading,
    error,
    hasSeeded,
    seedUsers,
    reset,
  };
}
