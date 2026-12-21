import { httpClient } from "@/lib/http";
import type { SeedUsersRequest, SeedUsersResponse } from "../types";

export async function seedUsers(
  payload: SeedUsersRequest = {},
): Promise<SeedUsersResponse> {
  const response = await httpClient.post<SeedUsersResponse>(
    "/seed/users",
    payload,
  );
  return response.data;
}
