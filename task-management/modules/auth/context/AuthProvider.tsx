"use client";

import * as React from "react";
import { toast } from "@/components/ui/sonner";
import { registerTokenProvider } from "@/lib/http";
import type {
  AuthContextValue,
  AuthProviderProps,
  StoredAuthSession,
  VerifyTwoFactorResponse,
} from "../types";
import {
  clearStoredSession,
  readStoredSession,
  writeStoredSession,
} from "../utils/auth.utils";

export const AuthContext = React.createContext<AuthContextValue | null>(null);

const listeners = new Set<() => void>();
let hasCachedSnapshot = false;
let cachedRaw: string | null = null;
let cachedSession: StoredAuthSession | null = null;

function subscribeToSession(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function notifySessionChange(): void {
  hasCachedSnapshot = false;
  cachedRaw = null;
  cachedSession = null;
  for (const listener of listeners) {
    listener();
  }
}

function getSessionSnapshot(): StoredAuthSession | null {
  const session = readStoredSession();
  const serialized = session ? JSON.stringify(session) : null;
  if (!hasCachedSnapshot || serialized !== cachedRaw) {
    hasCachedSnapshot = true;
    cachedRaw = serialized;
    cachedSession = session;
  }
  return cachedSession;
}

function getServerSessionSnapshot(): StoredAuthSession | null {
  return null;
}

function getHydratedSnapshot(): boolean {
  return true;
}

function getServerHydratedSnapshot(): boolean {
  return false;
}

const subscribeNoop = () => () => {};

export function AuthProvider({ children }: AuthProviderProps) {
  const session = React.useSyncExternalStore(
    subscribeToSession,
    getSessionSnapshot,
    getServerSessionSnapshot,
  );
  const isHydrated = React.useSyncExternalStore(
    subscribeNoop,
    getHydratedSnapshot,
    getServerHydratedSnapshot,
  );

  const token = session?.token ?? null;
  const user = session?.user ?? null;
  const tokenRef = React.useRef<string | null>(token);

  React.useEffect(() => {
    tokenRef.current = token;
  }, [token]);

  React.useEffect(() => {
    registerTokenProvider(() => tokenRef.current);
    return () => {
      registerTokenProvider(null);
    };
  }, []);

  const setSession = React.useCallback(
    (authResponse: VerifyTwoFactorResponse) => {
      const nextSession: StoredAuthSession = {
        token: authResponse.access_token,
        user: authResponse.user,
      };
      tokenRef.current = nextSession.token;
      writeStoredSession(nextSession);
      notifySessionChange();
    },
    [],
  );

  const logout = React.useCallback(() => {
    tokenRef.current = null;
    clearStoredSession();
    notifySessionChange();
    toast.success("Signed out.");
  }, []);

  const value = React.useMemo<AuthContextValue>(
    () => ({
      token,
      user,
      isAuthenticated: Boolean(token && user),
      isHydrated,
      setSession,
      logout,
    }),
    [token, user, isHydrated, setSession, logout],
  );

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}
