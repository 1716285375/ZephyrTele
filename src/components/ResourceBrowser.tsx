import {
  ArrowClockwise,
  CheckSquare,
  DownloadSimple,
  File,
  MagnifyingGlass,
  SpinnerGap
} from "@phosphor-icons/react";
import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import type { GroupSummary, ResourceKind } from "../types";
import { api } from "../platform";
import { initials } from "../lib/format";
import { ResourceRow, resourceKinds } from "./ResourceTable";

interface ResourceBrowserProps {
  groups: GroupSummary[];
  selectedId: number | null;
  syncing: boolean;
  downloading: boolean;
  onSelect: (groupId: number) => void;
  onSync: (groupId: number) => void;
  onDownload: (groupId: number, resourceIds: string[]) => void;
}

export function ResourceBrowser({ groups, selectedId, syncing, downloading, onSelect, onSync, onDownload }: ResourceBrowserProps) {
  const group = groups.find((item) => item.id === selectedId) ?? groups[0];
  const [kind, setKind] = useState<ResourceKind | "all">("all");
  const [search, setSearch] = useState("");
  const [batchSize, setBatchSize] = useState(20);
  const [selectedIds, setSelectedIds] = useState<Set<string>>(() => new Set());
  const resources = useQuery({
    queryKey: ["resources", group?.id],
    queryFn: () => api.listResources(group!.id),
    enabled: Boolean(group)
  });
  const filtered = useMemo(() => {
    const query = search.trim().toLowerCase();
    return (resources.data ?? []).filter((item) => {
      const matchesKind = kind === "all" || item.kind === kind;
      const matchesSearch = !query || `${item.text} ${item.file_name ?? ""}`.toLowerCase().includes(query);
      return matchesKind && matchesSearch;
    });
  }, [kind, resources.data, search]);
  const selectedResourceIds = useMemo(
    () => (resources.data ?? []).filter((item) => selectedIds.has(item.id)).map((item) => item.id),
    [resources.data, selectedIds]
  );
  const allVisibleSelected = filtered.length > 0 && filtered.every((item) => selectedIds.has(item.id));

  useEffect(() => {
    setSelectedIds(new Set());
  }, [group?.id]);

  useEffect(() => {
    if (!resources.data) return;
    const available = new Set(resources.data.map((item) => item.id));
    setSelectedIds((current) => new Set([...current].filter((id) => available.has(id))));
  }, [resources.data]);

  const toggleVisible = () => {
    setSelectedIds((current) => {
      const next = new Set(current);
      if (allVisibleSelected) filtered.forEach((item) => next.delete(item.id));
      else filtered.forEach((item) => next.add(item.id));
      return next;
    });
  };

  const selectFirst = () => {
    const count = Math.max(0, Math.min(batchSize, filtered.length));
    setSelectedIds(new Set(filtered.slice(0, count).map((item) => item.id)));
  };

  if (!group) {
    return <section className="panel empty-state"><File size={40} weight="duotone" /><h3>没有可浏览的群组</h3><p>先在右上角连接 Telegram 并刷新会话。</p></section>;
  }

  return (
    <div className="resource-layout">
      <aside className="group-rail panel">
        <div className="compact-heading"><span>群组</span><em>{groups.length}</em></div>
        {groups.map((item, index) => (
          <button key={item.id} className={item.id === group.id ? "rail-group active" : "rail-group"} onClick={() => onSelect(item.id)}>
            <span className={`avatar small avatar-${index % 4}`}>{initials(item.title)}</span>
            <span><strong>{item.title}</strong><small>{item.synced_resources} 项资源</small></span>
          </button>
        ))}
      </aside>

      <section className="panel resource-panel">
        <div className="resource-header">
          <div><span className="eyebrow">RESOURCE LIBRARY</span><h2>{group.title}</h2><p>{group.synced_messages} 条消息 · {group.synced_resources} 项资源</p></div>
          <div className="button-row">
            <button className="secondary-button" disabled={syncing} onClick={() => onSync(group.id)}>{syncing ? <SpinnerGap className="spin" /> : <ArrowClockwise />}同步消息</button>
            <button className="primary-button compact" disabled={downloading || selectedResourceIds.length === 0} onClick={() => onDownload(group.id, selectedResourceIds)}>{downloading ? <SpinnerGap className="spin" /> : <DownloadSimple weight="bold" />}下载已选 ({selectedResourceIds.length})</button>
          </div>
        </div>

        <div className="resource-toolbar">
          <div className="kind-tabs">
            {resourceKinds.map(({ id, label, icon: Icon }) => <button key={id} className={kind === id ? "active" : ""} onClick={() => setKind(id)}><Icon />{label}</button>)}
          </div>
          <label className="search-box"><MagnifyingGlass /><input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="搜索当前资源" /></label>
        </div>

        <div className="selection-toolbar">
          <button className={allVisibleSelected ? "selection-toggle active" : "selection-toggle"} onClick={toggleVisible} disabled={filtered.length === 0}>
            <CheckSquare weight={allVisibleSelected ? "fill" : "regular"} />{allVisibleSelected ? "取消当前筛选" : "选择当前筛选"}
          </button>
          <span>已选 <strong>{selectedResourceIds.length}</strong> 项</span>
          <div className="selection-batch">
            <label>前 <input type="number" min={1} max={Math.max(filtered.length, 1)} value={batchSize} onChange={(event) => setBatchSize(Math.max(1, Number(event.target.value) || 1))} /> 项</label>
            <button onClick={selectFirst} disabled={filtered.length === 0}>按数量选择</button>
          </div>
          <button className="selection-clear" onClick={() => setSelectedIds(new Set())} disabled={selectedIds.size === 0}>清空</button>
        </div>

        <div className="resource-scroll">
          {resources.isLoading ? <div className="loading-state"><SpinnerGap className="spin" />读取本地索引…</div> : filtered.length === 0 ? (
            <div className="empty-state compact-empty"><File size={34} weight="duotone" /><h3>当前筛选没有资源</h3><p>点击“同步消息”从 Telegram 建立本地索引。</p></div>
          ) : (
            <div className="resource-list">
              {filtered.map((item) => (
                <ResourceRow
                  key={item.id}
                  item={item}
                  selected={selectedIds.has(item.id)}
                  onSelectedChange={(selected) => setSelectedIds((current) => {
                    const next = new Set(current);
                    if (selected) next.add(item.id);
                    else next.delete(item.id);
                    return next;
                  })}
                />
              ))}
            </div>
          )}
        </div>
      </section>
    </div>
  );
}
