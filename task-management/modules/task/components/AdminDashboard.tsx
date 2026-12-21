"use client";

import * as React from "react";
import { RefreshCwIcon } from "lucide-react";

import { AsyncState } from "@/components/ui/async-state";
import { Button } from "@/components/ui/button";
import { useAdminTasks } from "../hooks/useAdminTasks";
import { AdminAssignBar } from "./AdminAssignBar";
import { AdminTaskRow } from "./AdminTaskRow";
import { CreateTaskForm } from "./CreateTaskForm";

export function AdminDashboard() {
  const {
    tasks,
    total,
    users,
    selectedTaskIds,
    assigneeEmail,
    isLoading,
    isCreating,
    isAssigning,
    error,
    setAssigneeEmail,
    toggleSelection,
    clearSelection,
    createTask,
    assignSelectedTasks,
    reload,
  } = useAdminTasks();

  const assignedToAssignee = React.useMemo(() => {
    if (!assigneeEmail) return 0;
    return tasks.filter((task) => task.assigned_to === assigneeEmail).length;
  }, [tasks, assigneeEmail]);

  return (
    <div className="space-y-6">
      <CreateTaskForm isCreating={isCreating} onCreate={createTask} />

      <section
        aria-labelledby="admin-tasks-heading"
        className="space-y-4 rounded-xl border bg-card p-6 text-card-foreground shadow-xs"
      >
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="space-y-1">
            <h2
              id="admin-tasks-heading"
              className="text-lg font-semibold tracking-tight"
            >
              All tasks
            </h2>
            <div className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
              <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium">
                {total} tasks created
              </span>
              {assigneeEmail && (
                <span className="rounded-full bg-muted px-2.5 py-0.5 font-medium">
                  {assignedToAssignee} assigned to {assigneeEmail}
                </span>
              )}
            </div>
          </div>

          <Button
            variant="outline"
            size="sm"
            loading={isLoading}
            onClick={() => void reload()}
          >
            <RefreshCwIcon aria-hidden="true" />
            Refresh tasks
          </Button>
        </div>

        <AdminAssignBar
          users={users}
          assigneeEmail={assigneeEmail}
          selectedCount={selectedTaskIds.length}
          isAssigning={isAssigning}
          onAssigneeChange={setAssigneeEmail}
          onAssign={() => void assignSelectedTasks()}
          onClearSelection={clearSelection}
        />

        <AsyncState
          loading={isLoading}
          error={error}
          data={tasks}
          onRetry={() => void reload()}
          label="tasks"
          empty={{
            title: "No tasks yet",
            description:
              "Use the Create task form above to add your first task and assign it to a team member.",
          }}
        >
          {(items) => (
            <ul className="divide-y rounded-lg border">
              {items.map((task) => (
                <AdminTaskRow
                  key={task.id}
                  task={task}
                  selected={selectedTaskIds.includes(task.id)}
                  disabled={isAssigning}
                  onToggle={toggleSelection}
                />
              ))}
            </ul>
          )}
        </AsyncState>
      </section>
    </div>
  );
}
