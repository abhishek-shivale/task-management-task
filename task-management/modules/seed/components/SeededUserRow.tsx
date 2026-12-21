"use client";

import {
  CheckCircle2Icon,
  ShieldCheckIcon,
  UserCheckIcon,
  UserIcon,
} from "lucide-react";

import type { SeededUserRowProps } from "../types";

export function SeededUserRow({ user }: SeededUserRowProps) {
  const isAdmin = user.role === "admin";

  return (
    <li className="flex flex-col gap-3 p-4 sm:flex-row sm:items-center sm:justify-between">
      <div className="min-w-0 space-y-0.5">
        <div className="flex items-center gap-2">
          <span className="truncate font-medium text-foreground">
            {user.full_name}
          </span>
          <span
            className={
              isAdmin
                ? "inline-flex items-center gap-1 rounded-full bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground"
                : "inline-flex items-center gap-1 rounded-full bg-secondary px-2 py-0.5 text-xs font-medium text-secondary-foreground"
            }
          >
            {isAdmin ? (
              <ShieldCheckIcon className="size-3" aria-hidden="true" />
            ) : (
              <UserIcon className="size-3" aria-hidden="true" />
            )}
            {user.role}
          </span>
        </div>
        <p className="truncate text-sm text-muted-foreground">{user.email}</p>
        <p className="font-mono text-xs text-muted-foreground">ID: {user.id}</p>
      </div>

      <span
        className={
          user.created
            ? "inline-flex w-fit shrink-0 items-center gap-1.5 rounded-full border border-border bg-accent px-2.5 py-1 text-xs font-medium text-accent-foreground"
            : "inline-flex w-fit shrink-0 items-center gap-1.5 rounded-full border border-border bg-muted px-2.5 py-1 text-xs font-medium text-muted-foreground"
        }
      >
        {user.created ? (
          <CheckCircle2Icon className="size-3.5 text-primary" aria-hidden="true" />
        ) : (
          <UserCheckIcon className="size-3.5" aria-hidden="true" />
        )}
        {user.created ? "Created" : "Already exists"}
      </span>
    </li>
  );
}
