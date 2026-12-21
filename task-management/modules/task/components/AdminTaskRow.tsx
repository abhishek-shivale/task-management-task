"use client";

import { UserIcon } from "lucide-react";

import { Checkbox } from "@/components/ui/checkbox";
import { Label } from "@/components/ui/label";
import type { AdminTaskRowProps } from "../types";
import {
  formatPriorityLabel,
  formatStatusLabel,
} from "../utils/task.utils";

export function AdminTaskRow({
  task,
  selected,
  disabled,
  onToggle,
}: AdminTaskRowProps) {
  const checkboxId = `select-task-${task.id}`;

  return (
    <li className="flex flex-col gap-3 p-4 sm:flex-row sm:items-start sm:justify-between">
      <div className="flex min-w-0 items-start gap-3">
        <Checkbox
          id={checkboxId}
          checked={selected}
          disabled={disabled}
          onCheckedChange={() => onToggle(task.id)}
          className="mt-0.5"
        />
        <div className="min-w-0 space-y-1">
          <Label
            htmlFor={checkboxId}
            className="cursor-pointer font-medium leading-snug text-foreground"
          >
            {task.title}
          </Label>
          {task.description && (
            <p className="text-sm text-muted-foreground">{task.description}</p>
          )}
          <div className="flex flex-wrap items-center gap-2 pt-0.5 text-xs">
            <span className="rounded-full border bg-secondary px-2 py-0.5 font-medium text-secondary-foreground">
              {formatStatusLabel(task.status)}
            </span>
            <span className="rounded-full border bg-muted px-2 py-0.5 font-medium text-muted-foreground">
              Priority: {formatPriorityLabel(task.priority)}
            </span>
          </div>
        </div>
      </div>

      <span
        className={
          task.assigned_to
            ? "inline-flex w-fit shrink-0 items-center gap-1.5 rounded-full border bg-accent px-2.5 py-1 text-xs font-medium text-accent-foreground"
            : "inline-flex w-fit shrink-0 items-center gap-1.5 rounded-full border bg-muted px-2.5 py-1 text-xs font-medium text-muted-foreground"
        }
      >
        <UserIcon className="size-3.5" aria-hidden="true" />
        {task.assigned_to ?? "Unassigned"}
      </span>
    </li>
  );
}
