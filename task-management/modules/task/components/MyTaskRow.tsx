"use client";

import { UserIcon } from "lucide-react";

import type { MyTaskRowProps } from "../types";
import {
  formatPriorityLabel,
  formatStatusLabel,
} from "../utils/task.utils";

export function MyTaskRow({ task }: MyTaskRowProps) {
  return (
    <li className="flex flex-col gap-3 p-4 sm:flex-row sm:items-center sm:justify-between">
      <div className="min-w-0 space-y-1">
        <p className="font-medium text-foreground">{task.title}</p>
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <span className="rounded-full border bg-secondary px-2 py-0.5 font-medium text-secondary-foreground">
            {formatStatusLabel(task.status)}
          </span>
          <span className="rounded-full border bg-muted px-2 py-0.5 font-medium text-muted-foreground">
            Priority: {formatPriorityLabel(task.priority)}
          </span>
        </div>
      </div>

      <span className="inline-flex w-fit shrink-0 items-center gap-1.5 rounded-full border bg-accent px-2.5 py-1 text-xs font-medium text-accent-foreground">
        <UserIcon className="size-3.5" aria-hidden="true" />
        {task.assigned_to}
      </span>
    </li>
  );
}
