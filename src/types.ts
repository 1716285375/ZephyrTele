export type AuthStatus = "disconnected" | "code_required" | "password_required" | "connected";

export type ResourceKind =
  | "text"
  | "photo"
  | "video"
  | "audio"
  | "voice"
  | "gif"
  | "sticker"
  | "file"
  | "link"
  | "poll";

export interface AppSettings {
  api_id: number | null;
  api_hash_set: boolean;
  proxy_url: string | null;
  output_dir: string;
  concurrent_downloads: number;
  message_batch_size: number;
  skip_large_video_mb: number;
}

export interface AuthState {
  status: AuthStatus;
  display_name: string | null;
  phone: string | null;
  password_hint: string | null;
}

export interface GroupSummary {
  id: number;
  title: string;
  username: string | null;
  kind: "user" | "group" | "channel";
  unread_count: number;
  last_message_at: string | null;
  synced_messages: number;
  synced_resources: number;
}

export interface ResourceItem {
  id: string;
  group_id: number;
  message_id: number;
  kind: ResourceKind;
  text: string;
  file_name: string | null;
  mime_type: string | null;
  size: number | null;
  created_at: string;
  local_path: string | null;
}

export type TaskStatus = "queued" | "running" | "completed" | "failed" | "cancelled";

export interface DownloadTask {
  id: string;
  group_id: number;
  title: string;
  status: TaskStatus;
  completed: number;
  total: number;
  skipped: number;
  current_file: string | null;
  error: string | null;
  created_at: string;
}

export interface DashboardSnapshot {
  settings: AppSettings;
  auth: AuthState;
  groups: GroupSummary[];
  tasks: DownloadTask[];
  resource_counts: Record<ResourceKind, number>;
  downloaded_counts: Record<ResourceKind, number>;
}

export interface SyncResult {
  group_id: number;
  imported_messages: number;
  imported_resources: number;
}
