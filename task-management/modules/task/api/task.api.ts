import { httpClient } from "@/lib/http";
import type {
  AssignTasksRequest,
  AssignTasksResponse,
  CreateTaskRequest,
  TaskDetail,
  TasksListResponse,
  UpdateTaskRequest,
  UsersListResponse,
  ViewMyTasksResponse,
} from "../types";

export async function fetchUsers(): Promise<UsersListResponse> {
  const response = await httpClient.get<UsersListResponse>("/users");
  return response.data;
}

export async function fetchAllTasks(): Promise<TasksListResponse> {
  const response = await httpClient.get<TasksListResponse>("/tasks");
  return response.data;
}

export async function createTask(
  payload: CreateTaskRequest,
): Promise<TaskDetail> {
  const response = await httpClient.post<TaskDetail>("/tasks", payload);
  return response.data;
}

export async function assignTasks(
  payload: AssignTasksRequest,
): Promise<AssignTasksResponse> {
  const response = await httpClient.post<AssignTasksResponse>(
    "/tasks/assign",
    payload,
  );
  return response.data;
}

export async function updateTask(
  id: string,
  payload: UpdateTaskRequest,
): Promise<TaskDetail> {
  const response = await httpClient.patch<TaskDetail>(`/tasks/${id}`, payload);
  return response.data;
}

export async function fetchMyTasks(): Promise<ViewMyTasksResponse> {
  const response = await httpClient.get<ViewMyTasksResponse>(
    "/tasks/view-my-tasks",
  );
  return response.data;
}
