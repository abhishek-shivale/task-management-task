/**
 * Lifecycle status values supported by backend task records.
 * Used across admin task management and staff assigned-task views.
 */
export type TaskStatus = "todo" | "in_progress" | "done";

/**
 * Priority levels supported by backend task records.
 * Mirrors the API enum for task creation, updates, and display badges.
 */
export type TaskPriority = "low" | "medium" | "high";
