import type { ApiError } from "@/lib/http";
import type { BaseUser, TaskPriority, TaskStatus } from "@/types";

/**
 * Full task record returned by admin endpoints (`GET /tasks`, `POST /tasks`, `PATCH /tasks/{id}`).
 * Includes ownership, assignment, and timestamp metadata.
 */
export interface TaskDetail {
  id: string;
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
  created_by_id: string;
  assigned_to_id: string | null;
  assigned_to: string | null;
  created_at: string;
  updated_at: string;
}

/**
 * Lightweight assigned task item returned by `GET /tasks/view-my-tasks`.
 * Contains the subset of fields displayed in the staff dashboard.
 */
export interface MyTaskItem {
  id: string;
  title: string;
  status: TaskStatus;
  priority: TaskPriority;
  assigned_to: string;
}

/**
 * Summary block returned by `GET /tasks/view-my-tasks`.
 * Reports the total number of tasks assigned to the authenticated user.
 */
export interface MyTasksSummary {
  total_assigned_tasks: number;
}

/**
 * Cache metadata returned by `GET /tasks/view-my-tasks`.
 * Indicates whether the response was served from Redis cache (`hit: true`).
 */
export interface MyTasksCacheInfo {
  hit: boolean;
}

/**
 * User identity snippet returned inside `GET /tasks/view-my-tasks`.
 * Confirms the email and role scope used for the assigned-task query.
 */
export interface MyTasksUserInfo {
  email: string;
  role: "admin" | "staff";
}

/**
 * Response payload returned by `GET /tasks/view-my-tasks`.
 * Combines assigned tasks with summary counts and cache hit metadata.
 */
export interface ViewMyTasksResponse {
  user: MyTasksUserInfo;
  tasks: MyTaskItem[];
  summary: MyTasksSummary;
  cache: MyTasksCacheInfo;
}

/**
 * Request body sent to `POST /tasks` to create a new task as an admin.
 * Supports optional description, initial status, and assignee ID.
 */
export interface CreateTaskRequest {
  title: string;
  description?: string;
  priority: TaskPriority;
  status?: TaskStatus;
  assigned_to_id?: string | null;
}

/**
 * Request body sent to `PATCH /tasks/{id}` to update fields on an existing task.
 * Only provided fields are updated by the backend.
 */
export interface UpdateTaskRequest {
  title?: string;
  description?: string;
  status?: TaskStatus;
  priority?: TaskPriority;
  assigned_to_id?: string;
}

/**
 * Request body sent to `POST /tasks/assign` to bulk-assign tasks to a user.
 * Accepts either `assigned_to_email` or `assigned_to_id` alongside task IDs.
 */
export interface AssignTasksRequest {
  task_ids: string[];
  assigned_to_email?: string;
  assigned_to_id?: string;
}

/**
 * Response returned by `POST /tasks/assign` after bulk assignment completes.
 * Confirms the target user, assigned task count, and updated task IDs.
 */
export interface AssignTasksResponse {
  message: string;
  assigned_to: string;
  assigned_count: number;
  task_ids: string[];
}

/**
 * Response returned by `GET /users` for admin assignee selection.
 * Lists all registered users with their IDs, emails, names, and roles.
 */
export interface UsersListResponse {
  users: BaseUser[];
}

/**
 * Response returned by `GET /tasks` for the admin task dashboard.
 * Provides all tasks alongside the total count reported by the backend.
 */
export interface TasksListResponse {
  tasks: TaskDetail[];
  total: number;
}

/**
 * State and actions returned by the `useAdminTasks` custom hook.
 * Coordinates task fetching, creation, row selection, and bulk assignment.
 */
export interface UseAdminTasksResult {
  tasks: TaskDetail[];
  total: number;
  users: BaseUser[];
  selectedTaskIds: string[];
  assigneeEmail: string;
  isLoading: boolean;
  isCreating: boolean;
  isAssigning: boolean;
  error: ApiError | Error | null;
  setAssigneeEmail: (email: string) => void;
  toggleSelection: (taskId: string) => void;
  clearSelection: () => void;
  createTask: (payload: CreateTaskRequest) => Promise<TaskDetail | null>;
  assignSelectedTasks: () => Promise<AssignTasksResponse | null>;
  reload: () => Promise<void>;
}

/**
 * State and actions returned by the `useMyTasks` custom hook.
 * Manages staff task fetching, cache status refresh, and RBAC 403 verification.
 */
export interface UseMyTasksResult {
  data: ViewMyTasksResponse | null;
  isLoading: boolean;
  isRefreshing: boolean;
  error: ApiError | Error | null;
  forbiddenError: ApiError | Error | null;
  isAttemptingForbidden: boolean;
  reload: () => Promise<void>;
  attemptForbiddenCreateTask: () => Promise<void>;
}

/**
 * Props for `CreateTaskForm`, rendering the admin task creation inputs.
 * Delegates submission state and task creation to the parent dashboard.
 */
export interface CreateTaskFormProps {
  isCreating: boolean;
  onCreate: (payload: CreateTaskRequest) => Promise<TaskDetail | null>;
}

/**
 * Props for `AdminTaskRow`, rendering a selectable task entry in the admin list.
 * Exposes selection toggle state alongside status, priority, and assignee badges.
 */
export interface AdminTaskRowProps {
  task: TaskDetail;
  selected: boolean;
  disabled: boolean;
  onToggle: (taskId: string) => void;
}

/**
 * Props for `AdminAssignBar`, rendering the assignee dropdown and assign button.
 * Bulk-assigns all checked tasks to the selected user email.
 */
export interface AdminAssignBarProps {
  users: BaseUser[];
  assigneeEmail: string;
  selectedCount: number;
  isAssigning: boolean;
  onAssigneeChange: (email: string) => void;
  onAssign: () => void;
  onClearSelection: () => void;
}

/**
 * Props for `MyTaskRow`, rendering a single assigned task in the staff dashboard.
 * Shows task title, status badge, priority badge, and assignee email.
 */
export interface MyTaskRowProps {
  task: MyTaskItem;
}

/**
 * Props for `ForbiddenActionCard`, demonstrating backend RBAC enforcement.
 * Calls `POST /tasks` as a staff user and renders the expected 403 response.
 */
export interface ForbiddenActionCardProps {
  isAttempting: boolean;
  error: ApiError | Error | null;
  onAttempt: () => void;
}
