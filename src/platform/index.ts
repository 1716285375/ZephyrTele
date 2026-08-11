import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  AuthState,
  DashboardSnapshot,
  DownloadTask,
  ResourceItem,
  ResourceKind,
  SyncResult
} from "../types";
import { demoResources, demoSnapshot } from "../demo";

const inTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!inTauri()) {
    throw new Error("此操作需要在 ZephyrTele 桌面应用中运行");
  }
  return invoke<T>(command, args);
}

export const api = {
  isDesktop: inTauri,
  snapshot: () => inTauri() ? call<DashboardSnapshot>("get_dashboard_snapshot") : Promise.resolve(demoSnapshot),
  saveSettings: (settings: AppSettings & { api_hash?: string }) =>
    call<AppSettings>("save_settings", { settings }),
  requestLoginCode: (phone: string) => call<AuthState>("request_login_code", { phone }),
  confirmLogin: (code: string) => call<AuthState>("confirm_login", { code }),
  confirmPassword: (password: string) => call<AuthState>("confirm_password", { password }),
  logout: () => call<AuthState>("logout"),
  refreshGroups: () => call<DashboardSnapshot>("refresh_groups"),
  syncGroup: (groupId: number, limit: number) => call<SyncResult>("sync_group", { groupId, limit }),
  listResources: (groupId: number, kind?: ResourceKind) => inTauri()
    ? call<ResourceItem[]>("list_resources", { groupId, kind: kind ?? null })
    : Promise.resolve(demoResources.filter((item) => item.group_id === groupId && (!kind || item.kind === kind))),
  listDownloadedResources: (kind?: ResourceKind) => inTauri()
    ? call<ResourceItem[]>("list_downloaded_resources", { kind: kind ?? null })
    : Promise.resolve(demoResources.filter((item) => item.local_path && (!kind || item.kind === kind))),
  startDownload: (groupId: number, resourceIds: string[]) =>
    call<DownloadTask>("start_download", { groupId, resourceIds }),
  cancelTask: (taskId: string) => call<void>("cancel_download", { taskId }),
  onTaskProgress: async (handler: (task: DownloadTask) => void): Promise<UnlistenFn> => {
    if (!inTauri()) return () => undefined;
    return listen<DownloadTask>("download-progress", ({ payload }) => handler(payload));
  }
};
