import { httpClient } from "@/lib/http";
import type { BaseUser } from "@/types";
import type {
  DevEmailLogResponse,
  LoginChallengeResponse,
  LoginRequest,
  VerifyTwoFactorRequest,
  VerifyTwoFactorResponse,
} from "../types";

export async function loginRequest(
  payload: LoginRequest,
): Promise<LoginChallengeResponse> {
  const response = await httpClient.post<LoginChallengeResponse>(
    "/auth/login",
    payload,
  );
  return response.data;
}

export async function verifyTwoFactorRequest(
  payload: VerifyTwoFactorRequest,
): Promise<VerifyTwoFactorResponse> {
  const response = await httpClient.post<VerifyTwoFactorResponse>(
    "/auth/verify-2fa",
    payload,
  );
  return response.data;
}

export async function fetchLatestDevEmail(
  email?: string,
): Promise<DevEmailLogResponse> {
  const response = await httpClient.get<DevEmailLogResponse>(
    "/dev/email-logs/latest",
    {
      params: email ? { email } : undefined,
    },
  );
  return response.data;
}

export async function fetchCurrentUser(): Promise<BaseUser> {
  const response = await httpClient.get<BaseUser>("/auth/me");
  return response.data;
}
