"use client";

import { Skeleton } from "@/components/ui/skeleton";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/components/ui/tabs";
import { LoginPanel, useAuth } from "@/modules/auth";
import { SeedUsersPanel } from "@/modules/seed";
import { AdminDashboard, StaffDashboard } from "@/modules/task";
import { AppHeader } from "./AppHeader";

export function AppShell() {
  const { user, isAuthenticated, isHydrated } = useAuth();

  return (
    <div className="min-h-dvh flex-1 bg-background text-foreground">
      <AppHeader />

      <main className="mx-auto w-full max-w-4xl px-6 py-8">
        {!isHydrated ? (
          <div className="space-y-4" role="status" aria-busy="true">
            <span className="sr-only">Loading application…</span>
            <Skeleton className="h-10 w-64" />
            <Skeleton className="h-64 w-full rounded-xl" />
          </div>
        ) : !isAuthenticated || !user ? (
          <Tabs defaultValue="login" className="gap-6">
            <TabsList>
              <TabsTrigger value="login">Sign In (2FA)</TabsTrigger>
              <TabsTrigger value="seed">Seed Demo Users</TabsTrigger>
            </TabsList>

            <TabsContent value="login">
              <LoginPanel />
            </TabsContent>

            <TabsContent value="seed">
              <SeedUsersPanel />
            </TabsContent>
          </Tabs>
        ) : user.role === "admin" ? (
          <AdminDashboard />
        ) : (
          <StaffDashboard />
        )}
      </main>
    </div>
  );
}
