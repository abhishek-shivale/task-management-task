"use client"

import * as React from "react"
import { AlertCircleIcon, InboxIcon } from "lucide-react"

import { cn } from "@/lib/utils"
import { Button } from "@/components/ui/button"
import { Skeleton } from "@/components/ui/skeleton"

export interface AsyncStateProps<T> {
  /** True while the first load is running. */
  loading: boolean
  /** Any error from the request. Shown with a retry button when `onRetry` is set. */
  error?: unknown
  /** The loaded data. `undefined`/`null` while loading. */
  data: T | undefined | null
  /** Decides when loaded data counts as empty. Defaults to: null, or an array with no items. */
  isEmpty?: (data: T) => boolean
  /** Rendered only when data is loaded and not empty. */
  children: (data: T) => React.ReactNode
  /** What to show while loading. Defaults to three skeleton rows. */
  loadingFallback?: React.ReactNode
  /** Empty state. Say what is missing and how to add it. */
  empty?: { title: string; description?: string; action?: React.ReactNode }
  /** Called by the "Try again" button in the error state. */
  onRetry?: () => void
  /** Short name of what is loading, read by screen readers ("orders"). */
  label?: string
  className?: string
}

const defaultIsEmpty = (data: unknown) =>
  data == null || (Array.isArray(data) && data.length === 0)

function errorMessage(error: unknown) {
  if (error instanceof Error) return error.message
  if (typeof error === "string") return error
  return "Something went wrong."
}

/**
 * Renders the loading, error, empty and loaded states of async data. AI-written
 * screens often draw only the happy path, so the page goes blank on a slow
 * request, crashes on an error, or shows nothing when the list is empty. This
 * component makes all four states explicit.
 *
 *   <AsyncState loading={isLoading} error={error} data={orders} onRetry={refetch}
 *     empty={{ title: "No orders yet", action: <Button>Create order</Button> }}>
 *     {(orders) => <OrderTable orders={orders} />}
 *   </AsyncState>
 */
export function AsyncState<T>({
  loading,
  error,
  data,
  isEmpty = defaultIsEmpty,
  children,
  loadingFallback,
  empty,
  onRetry,
  label = "content",
  className,
}: AsyncStateProps<T>) {
  if (error) {
    return (
      <div role="alert" data-state="error" className={cn("flex flex-col items-center gap-3 rounded-lg border border-dashed p-8 text-center", className)}>
        <AlertCircleIcon className="size-6 text-destructive" aria-hidden="true" />
        <div className="space-y-1">
          <p className="font-medium">Couldn&apos;t load {label}</p>
          <p className="text-sm text-muted-foreground">{errorMessage(error)}</p>
        </div>
        {onRetry && (
          <Button variant="outline" size="sm" onClick={onRetry}>
            Try again
          </Button>
        )}
      </div>
    )
  }

  if (loading || data === undefined) {
    return (
      <div role="status" aria-busy="true" aria-live="polite" data-state="loading" className={className}>
        <span className="sr-only">Loading {label}…</span>
        {loadingFallback ?? (
          <div className="space-y-2">
            <Skeleton className="h-8 w-full" />
            <Skeleton className="h-8 w-full" />
            <Skeleton className="h-8 w-2/3" />
          </div>
        )}
      </div>
    )
  }

  if (data === null || isEmpty(data)) {
    return (
      <div data-state="empty" className={cn("flex flex-col items-center gap-3 rounded-lg border border-dashed p-8 text-center", className)}>
        <InboxIcon className="size-6 text-muted-foreground" aria-hidden="true" />
        <div className="space-y-1">
          <p className="font-medium">{empty?.title ?? `No ${label} yet`}</p>
          {empty?.description && <p className="text-sm text-muted-foreground">{empty.description}</p>}
        </div>
        {empty?.action}
      </div>
    )
  }

  return <>{children(data)}</>
}
