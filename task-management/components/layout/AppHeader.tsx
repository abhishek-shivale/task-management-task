"use client";

import { ExternalLinkIcon, LogOutIcon, ShieldCheckIcon, UserIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { getApiBaseUrl } from "@/lib/http";
import { useAuth } from "@/modules/auth";

const MAILPIT_URL = "http://localhost:8025";

export function AppHeader() {
  const { user, isAuthenticated, logout } = useAuth();
  const docsUrl = `${getApiBaseUrl()}/docs`;

  return (
    <header className="border-b bg-card">
      <div className="mx-auto flex w-full max-w-4xl flex-col gap-3 px-6 py-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <h1 className="text-xl font-semibold tracking-tight text-foreground">
              Task Management
            </h1>
            {user && (
              <span
                className={
                  user.role === "admin"
                    ? "inline-flex items-center gap-1 rounded-full bg-primary px-2.5 py-0.5 text-xs font-medium text-primary-foreground"
                    : "inline-flex items-center gap-1 rounded-full bg-secondary px-2.5 py-0.5 text-xs font-medium text-secondary-foreground"
                }
              >
                {user.role === "admin" ? (
                  <ShieldCheckIcon className="size-3" aria-hidden="true" />
                ) : (
                  <UserIcon className="size-3" aria-hidden="true" />
                )}
                {user.role}
              </span>
            )}
          </div>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground">
            <a
              href={MAILPIT_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 hover:text-foreground hover:underline"
            >
              Mailpit Inbox
              <ExternalLinkIcon className="size-3" aria-hidden="true" />
            </a>
            <a
              href={docsUrl}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 hover:text-foreground hover:underline"
            >
              API Docs (Swagger)
              <ExternalLinkIcon className="size-3" aria-hidden="true" />
            </a>
          </div>
        </div>

        {isAuthenticated && user && (
          <div className="flex flex-wrap items-center gap-3">
            <span className="text-sm text-muted-foreground">{user.email}</span>
            <Button variant="outline" size="sm" onClick={logout}>
              <LogOutIcon aria-hidden="true" />
              Sign Out
            </Button>
          </div>
        )}
      </div>
    </header>
  );
}
