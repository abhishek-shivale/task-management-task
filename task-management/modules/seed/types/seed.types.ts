import type { BaseUser } from "@/types";
import type { ApiError } from "@/lib/http";

/**
 * Request body sent to `POST /seed/users`.
 * Omit `default_password` to let the backend apply its built-in default.
 */
export interface SeedUsersRequest {
  default_password?: string;
}

/**
 * User account returned by `POST /seed/users`, extending `BaseUser`.
 * `created` indicates whether the account was newly inserted or already existed.
 */
export interface SeededUser extends BaseUser {
  created: boolean;
}

/**
 * Success response payload returned by `POST /seed/users`.
 * Includes a status message alongside the seeded Admin and staff user records.
 */
export interface SeedUsersResponse {
  message: string;
  users: SeededUser[];
}

/**
 * Aggregate counts derived from a list of seeded user records.
 * Displayed in the results card header to summarize created versus existing accounts.
 */
export interface SeedUsersSummary {
  total: number;
  created: number;
  existing: number;
}

/**
 * State and actions exposed by the `useSeedUsers` custom hook.
 * Connects the seed UI components to the `POST /seed/users` API operation.
 */
export interface UseSeedUsersResult {
  users: SeededUser[];
  message: string | null;
  isLoading: boolean;
  error: ApiError | Error | null;
  hasSeeded: boolean;
  seedUsers: (payload?: SeedUsersRequest) => Promise<SeedUsersResponse | null>;
  reset: () => void;
}

/**
 * Props for the `SeedForm` component capturing an optional default password.
 * Delegates validation submission and form reset handling to the parent container.
 */
export interface SeedFormProps {
  password: string;
  passwordError: string | null;
  isLoading: boolean;
  canReset: boolean;
  onPasswordChange: (value: string) => void;
  onSubmit: () => void;
  onReset: () => void;
}

/**
 * Props for the `SeededUserRow` list item component.
 * Renders a single seeded user's identity, role badge, and creation status.
 */
export interface SeededUserRowProps {
  user: SeededUser;
}

/**
 * Props for the `SeedResultsCard` component wrapping `<AsyncState>`.
 * Displays loading skeletons, errors with retry, empty guidance, or seeded users.
 */
export interface SeedResultsCardProps {
  users: SeededUser[];
  message: string | null;
  summary: SeedUsersSummary;
  isLoading: boolean;
  error: ApiError | Error | null;
  hasSeeded: boolean;
  onRetry: () => void;
}
