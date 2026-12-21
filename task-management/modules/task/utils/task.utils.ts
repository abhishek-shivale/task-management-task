import type { TaskPriority, TaskStatus } from "@/types";

export const MIN_TASK_TITLE_LENGTH = 1;
export const MAX_TASK_TITLE_LENGTH = 200;
export const DEFAULT_ASSIGNEE_EMAIL = "jamesbond@example.com";

export function validateTaskTitle(title: string): string | null {
  const length = [...title.trim()].length;
  if (length < MIN_TASK_TITLE_LENGTH || length > MAX_TASK_TITLE_LENGTH) {
    return `Title must be between ${MIN_TASK_TITLE_LENGTH} and ${MAX_TASK_TITLE_LENGTH} characters.`;
  }
  return null;
}

export function toggleTaskSelection(
  selectedIds: string[],
  taskId: string,
): string[] {
  if (selectedIds.includes(taskId)) {
    return selectedIds.filter((id) => id !== taskId);
  }
  return [...selectedIds, taskId];
}

export function formatPriorityLabel(priority: TaskPriority): string {
  switch (priority) {
    case "high":
      return "High";
    case "medium":
      return "Medium";
    case "low":
      return "Low";
  }
}

export function formatStatusLabel(status: TaskStatus): string {
  switch (status) {
    case "todo":
      return "To Do";
    case "in_progress":
      return "In Progress";
    case "done":
      return "Done";
  }
}
