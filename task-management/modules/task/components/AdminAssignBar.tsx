"use client";

import { UserPlusIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import type { AdminAssignBarProps } from "../types";

export function AdminAssignBar({
  users,
  assigneeEmail,
  selectedCount,
  isAssigning,
  onAssigneeChange,
  onAssign,
  onClearSelection,
}: AdminAssignBarProps) {
  const selectId = "admin-assignee-select";

  return (
    <div className="flex flex-col gap-3 rounded-lg border bg-muted p-4 sm:flex-row sm:items-end sm:justify-between">
      <div className="grid gap-1.5 sm:min-w-[260px]">
        <Label htmlFor={selectId}>Assign selected tasks to</Label>
        <Select
          value={assigneeEmail}
          onValueChange={onAssigneeChange}
          disabled={isAssigning || users.length === 0}
        >
          <SelectTrigger id={selectId} className="w-full bg-background">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            {users.map((user) => (
              <SelectItem key={user.id} value={user.email}>
                {user.full_name} ({user.email})
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <Button
          loading={isAssigning}
          disabled={selectedCount === 0 || !assigneeEmail}
          onClick={onAssign}
        >
          <UserPlusIcon aria-hidden="true" />
          Assign Selected ({selectedCount})
        </Button>
        {selectedCount > 0 && (
          <Button
            variant="ghost"
            disabled={isAssigning}
            onClick={onClearSelection}
          >
            Clear selection
          </Button>
        )}
      </div>
    </div>
  );
}
