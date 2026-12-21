"use client";

import { useCallback, useEffect, useState } from "react";
import { toast } from "@/components/ui/sonner";
import { ApiError, formatApiError } from "@/lib/http";
import type { BaseUser } from "@/types";
import {
  assignTasks,
  createTask as createTaskRequest,
  fetchAllTasks,
  fetchUsers,
} from "../api/task.api";
import type {
  AssignTasksResponse,
  CreateTaskRequest,
  TaskDetail,
  UseAdminTasksResult,
} from "../types";
import {
  DEFAULT_ASSIGNEE_EMAIL,
  toggleTaskSelection,
} from "../utils/task.utils";

function resolveDefaultAssignee(users: BaseUser[], current: string): string {
  if (current && users.some((user) => user.email === current)) {
    return current;
  }
  const preferred = users.find((user) => user.email === DEFAULT_ASSIGNEE_EMAIL);
  if (preferred) return preferred.email;
  return users[0]?.email ?? "";
}

export function useAdminTasks(): UseAdminTasksResult {
  const [tasks, setTasks] = useState<TaskDetail[]>([]);
  const [total, setTotal] = useState(0);
  const [users, setUsers] = useState<BaseUser[]>([]);
  const [selectedTaskIds, setSelectedTaskIds] = useState<string[]>([]);
  const [assigneeEmail, setAssigneeEmail] = useState("");
  const [isLoading, setIsLoading] = useState(true);
  const [isCreating, setIsCreating] = useState(false);
  const [isAssigning, setIsAssigning] = useState(false);
  const [error, setError] = useState<ApiError | Error | null>(null);

  const loadData = useCallback(async () => {
    setIsLoading(true);
    setError(null);

    try {
      const [tasksResponse, usersResponse] = await Promise.all([
        fetchAllTasks(),
        fetchUsers(),
      ]);
      setTasks(tasksResponse.tasks);
      setTotal(tasksResponse.total);
      setUsers(usersResponse.users);
      setAssigneeEmail((prev) =>
        resolveDefaultAssignee(usersResponse.users, prev),
      );
    } catch (err) {
      const normalized =
        err instanceof Error
          ? err
          : new Error(formatApiError(err, "Failed to load admin tasks."));
      setError(normalized);
      toast.error(formatApiError(normalized, "Failed to load admin tasks."));
    } finally {
      setIsLoading(false);
    }
  }, []);

  useEffect(() => {
    let active = true;

    async function hydrate() {
      try {
        const [tasksResponse, usersResponse] = await Promise.all([
          fetchAllTasks(),
          fetchUsers(),
        ]);
        if (!active) return;
        setTasks(tasksResponse.tasks);
        setTotal(tasksResponse.total);
        setUsers(usersResponse.users);
        setAssigneeEmail((prev) =>
          resolveDefaultAssignee(usersResponse.users, prev),
        );
      } catch (err) {
        if (!active) return;
        const normalized =
          err instanceof Error
            ? err
            : new Error(formatApiError(err, "Failed to load admin tasks."));
        setError(normalized);
      } finally {
        if (active) setIsLoading(false);
      }
    }

    void hydrate();
    return () => {
      active = false;
    };
  }, []);

  const toggleSelection = useCallback((taskId: string) => {
    setSelectedTaskIds((prev) => toggleTaskSelection(prev, taskId));
  }, []);

  const clearSelection = useCallback(() => {
    setSelectedTaskIds([]);
  }, []);

  const createTask = useCallback(
    async (payload: CreateTaskRequest): Promise<TaskDetail | null> => {
      setIsCreating(true);
      try {
        const created = await createTaskRequest(payload);
        setTasks((prev) => [created, ...prev]);
        setTotal((prev) => prev + 1);
        toast.success(`Created task "${created.title}".`);
        return created;
      } catch (err) {
        toast.error(formatApiError(err, "Failed to create task."));
        return null;
      } finally {
        setIsCreating(false);
      }
    },
    [],
  );

  const assignSelectedTasks =
    useCallback(async (): Promise<AssignTasksResponse | null> => {
      if (selectedTaskIds.length === 0) {
        toast.error("Select at least one task to assign.");
        return null;
      }
      if (!assigneeEmail) {
        toast.error("Select a user to assign tasks to.");
        return null;
      }

      setIsAssigning(true);
      try {
        const response = await assignTasks({
          task_ids: selectedTaskIds,
          assigned_to_email: assigneeEmail,
        });
        toast.success(
          response.message ||
            `Assigned ${response.assigned_count} task(s) to ${response.assigned_to}.`,
        );
        setSelectedTaskIds([]);
        await loadData();
        return response;
      } catch (err) {
        toast.error(formatApiError(err, "Failed to assign tasks."));
        return null;
      } finally {
        setIsAssigning(false);
      }
    }, [selectedTaskIds, assigneeEmail, loadData]);

  return {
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
    reload: loadData,
  };
}
