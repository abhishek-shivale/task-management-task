import type * as React from "react"

import { cn } from "@/lib/utils"

/** Placeholder block shown while content loads. Hidden from screen readers; AsyncState announces the busy state. */
export function Skeleton({ className, ...props }: React.ComponentProps<"div">) {
  return (
    <div
      data-slot="skeleton"
      aria-hidden="true"
      className={cn("animate-pulse rounded-md bg-accent", className)}
      {...props}
    />
  )
}
