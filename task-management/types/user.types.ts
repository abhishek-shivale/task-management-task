/**
 * Role assigned to an application user account.
 * Mirrors the backend authorization roles used across auth and task features.
 */
export type UserRole = "admin" | "staff";

/**
 * Shared identity fields present on every user record across the application.
 * Feature modules extend this base shape with endpoint-specific fields.
 */
export interface BaseUser {
  id: string;
  full_name: string;
  email: string;
  role: UserRole;
}
