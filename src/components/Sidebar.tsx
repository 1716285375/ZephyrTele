import {
  Archive,
  DownloadSimple,
  GearSix,
  House,
  ListBullets,
  PaperPlaneTilt,
  UsersThree
} from "@phosphor-icons/react";
import type { Page } from "../store/ui";

const nav: Array<{ id: Page; label: string; icon: typeof House }> = [
  { id: "overview", label: "总览", icon: House },
  { id: "groups", label: "群组资源", icon: UsersThree },
  { id: "downloads", label: "已下载内容", icon: DownloadSimple },
  { id: "tasks", label: "下载任务", icon: ListBullets },
  { id: "settings", label: "设置", icon: GearSix }
];

interface SidebarProps {
  page: Page;
  taskCount: number;
  downloadedCounts: Record<string, number>;
  onNavigate: (page: Page) => void;
}

export function Sidebar({ page, taskCount, downloadedCounts, onNavigate }: SidebarProps) {
  const downloadedTotal = Object.values(downloadedCounts).reduce((total, count) => total + count, 0);
  return (
    <aside className="sidebar">
      <div className="brand">
        <span className="brand-mark"><PaperPlaneTilt weight="fill" /></span>
        <div><strong>ZephyrTele</strong><small>资源归档器</small></div>
      </div>
      <nav className="nav-list" aria-label="主导航">
        {nav.map(({ id, label, icon: Icon }) => (
          <button key={id} className={page === id ? "nav-item active" : "nav-item"} onClick={() => onNavigate(id)}>
            <Icon size={20} weight={page === id ? "fill" : "regular"} />
            <span>{label}</span>
            {id === "tasks" && taskCount > 0 && <em>{taskCount}</em>}
          </button>
        ))}
      </nav>
      <button className="sidebar-download-card" onClick={() => onNavigate("downloads")}>
        <span className="sidebar-download-icon"><DownloadSimple size={20} weight="bold" /></span>
        <span className="sidebar-download-copy">
          <small>已下载记录</small>
          <strong>{downloadedTotal} 项</strong>
          <em>图片 {downloadedCounts.photo ?? 0} · 视频 {downloadedCounts.video ?? 0} · 文件 {downloadedCounts.file ?? 0}</em>
        </span>
      </button>
      <div className="sidebar-note">
        <Archive size={20} />
        <div><strong>本地优先</strong><span>资源只写入你的设备</span></div>
      </div>
    </aside>
  );
}
