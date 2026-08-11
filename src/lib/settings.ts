import type { AppSettings } from "../types";

export function hasTelegramCredentials(
  settings: Pick<AppSettings, "api_id" | "api_hash_set">
): boolean {
  return Number.isInteger(settings.api_id) && (settings.api_id ?? 0) > 0 && settings.api_hash_set;
}
