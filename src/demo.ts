import type { DashboardSnapshot, ResourceItem } from "./types";

export const demoSnapshot: DashboardSnapshot = {
  settings: {
    api_id: null,
    api_hash_set: false,
    proxy_url: null,
    output_dir: "downloads",
    concurrent_downloads: 3,
    message_batch_size: 100,
    skip_large_video_mb: 100
  },
  auth: { status: "disconnected", display_name: null, phone: null, password_hint: null },
  groups: [
    {
      id: -10012001,
      title: "Rust 中文社区",
      username: "rust_zh",
      kind: "group",
      unread_count: 12,
      last_message_at: new Date().toISOString(),
      synced_messages: 328,
      synced_resources: 146
    },
    {
      id: -10012002,
      title: "Design Notes",
      username: null,
      kind: "channel",
      unread_count: 0,
      last_message_at: new Date(Date.now() - 86_400_000).toISOString(),
      synced_messages: 94,
      synced_resources: 38
    }
  ],
  tasks: [],
  resource_counts: {
    text: 304,
    photo: 82,
    video: 21,
    audio: 12,
    voice: 9,
    gif: 5,
    sticker: 7,
    file: 32,
    link: 47,
    poll: 3
  },
  downloaded_counts: {
    text: 14,
    photo: 8,
    video: 2,
    audio: 1,
    voice: 0,
    gif: 0,
    sticker: 0,
    file: 4,
    link: 3,
    poll: 0
  }
};

export const demoResources: ResourceItem[] = [
  {
    id: "demo-1",
    group_id: -10012001,
    message_id: 328,
    kind: "photo",
    text: "Rust ChinaConf 现场照片",
    file_name: "rust-conf.jpg",
    mime_type: "image/jpeg",
    size: 2_480_000,
    created_at: new Date().toISOString(),
    local_path: "downloads/Rust 中文社区/photos/rust-conf.jpg"
  },
  {
    id: "demo-2",
    group_id: -10012001,
    message_id: 327,
    kind: "file",
    text: "异步 Rust 学习资料",
    file_name: "async-rust.pdf",
    mime_type: "application/pdf",
    size: 8_920_000,
    created_at: new Date(Date.now() - 3_600_000).toISOString(),
    local_path: "downloads/Rust 中文社区/files/async-rust.pdf"
  },
  {
    id: "demo-3",
    group_id: -10012001,
    message_id: 326,
    kind: "text",
    text: "本周分享主题：用 Tokio 构建可靠的任务队列。欢迎在评论区留下问题。",
    file_name: null,
    mime_type: "text/markdown",
    size: 96,
    created_at: new Date(Date.now() - 7_200_000).toISOString(),
    local_path: null
  }
];
