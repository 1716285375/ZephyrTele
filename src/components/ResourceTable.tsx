import {
  ChatText,
  File,
  FileAudio,
  FileVideo,
  Image,
  LinkSimple,
  SmileySticker
} from "@phosphor-icons/react";
import { formatBytes, formatDate } from "../lib/format";
import type { ResourceItem, ResourceKind } from "../types";

export const resourceKinds: Array<{ id: ResourceKind | "all"; label: string; icon: typeof File }> = [
  { id: "all", label: "全部", icon: File },
  { id: "text", label: "消息", icon: ChatText },
  { id: "photo", label: "图片", icon: Image },
  { id: "video", label: "视频", icon: FileVideo },
  { id: "audio", label: "音频", icon: FileAudio },
  { id: "file", label: "文件", icon: File },
  { id: "link", label: "链接", icon: LinkSimple },
  { id: "sticker", label: "贴纸", icon: SmileySticker }
];

function resourceIcon(kind: ResourceKind) {
  if (kind === "photo") return Image;
  if (kind === "video" || kind === "gif") return FileVideo;
  if (kind === "audio" || kind === "voice") return FileAudio;
  if (kind === "link") return LinkSimple;
  if (kind === "text") return ChatText;
  if (kind === "sticker") return SmileySticker;
  return File;
}

interface ResourceRowProps {
  item: ResourceItem;
  groupTitle?: string;
  selected?: boolean;
  onSelectedChange?: (selected: boolean) => void;
}

export function ResourceRow({ item, groupTitle, selected = false, onSelectedChange }: ResourceRowProps) {
  const Icon = resourceIcon(item.kind);
  return (
    <article className={onSelectedChange ? "resource-row selectable" : "resource-row"}>
      {onSelectedChange && (
        <label className="resource-selector" title="选择此资源">
          <input type="checkbox" checked={selected} onChange={(event) => onSelectedChange(event.target.checked)} aria-label={`选择 ${item.file_name ?? `消息 ${item.message_id}`}`} />
          <span />
        </label>
      )}
      <span className={`file-icon kind-${item.kind}`}><Icon size={22} weight="duotone" /></span>
      <div className="resource-copy"><strong>{item.file_name ?? (item.kind === "text" ? `消息 #${item.message_id}` : item.text || `${item.kind} #${item.message_id}`)}</strong><p>{groupTitle ? `${groupTitle} · ` : ""}{item.text || item.mime_type || item.local_path || "无描述"}</p></div>
      <span className="resource-type">{item.kind}</span>
      <span className="resource-size">{formatBytes(item.size)}</span>
      <span className="resource-date">{formatDate(item.created_at)}</span>
      <span className={item.local_path ? "archive-state done" : "archive-state"}>{item.local_path ? "已归档" : "待归档"}</span>
    </article>
  );
}
