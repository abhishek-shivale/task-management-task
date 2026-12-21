"use client";

import * as React from "react";

import { useSeedUsers } from "../hooks/useSeedUsers";
import {
  buildSeedRequest,
  summarizeSeededUsers,
  validateOptionalPassword,
} from "../utils/seed.utils";
import { SeedForm } from "./SeedForm";
import { SeedResultsCard } from "./SeedResultsCard";

export function SeedUsersPanel() {
  const [password, setPassword] = React.useState("");
  const [passwordError, setPasswordError] = React.useState<string | null>(null);
  const { users, message, isLoading, error, hasSeeded, seedUsers, reset } =
    useSeedUsers();

  const submitSeed = React.useCallback(
    async (value: string) => {
      const validationError = validateOptionalPassword(value);
      setPasswordError(validationError);
      if (validationError) return;

      await seedUsers(buildSeedRequest(value));
    },
    [seedUsers],
  );

  const handlePasswordChange = (next: string) => {
    setPassword(next);
    if (passwordError) {
      setPasswordError(validateOptionalPassword(next));
    }
  };

  const handleReset = () => {
    setPassword("");
    setPasswordError(null);
    reset();
  };

  const summary = React.useMemo(() => summarizeSeededUsers(users), [users]);
  const canReset = !isLoading && (hasSeeded || error !== null || password.length > 0);

  return (
    <div className="space-y-6">
      <SeedForm
        password={password}
        passwordError={passwordError}
        isLoading={isLoading}
        canReset={canReset}
        onPasswordChange={handlePasswordChange}
        onSubmit={() => void submitSeed(password)}
        onReset={handleReset}
      />

      <SeedResultsCard
        users={users}
        message={message}
        summary={summary}
        isLoading={isLoading}
        error={error}
        hasSeeded={hasSeeded}
        onRetry={() => void submitSeed(password)}
      />
    </div>
  );
}
