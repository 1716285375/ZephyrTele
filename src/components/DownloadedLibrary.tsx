import { DownloadSimple, File, MagnifyingGlass, SpinnerGap } from "@phosphor-icons/react";
import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { api } from "../platform";
import type { GroupSummary, ResourceKind } from "../types";
import { ResourceRow, resourceKinds } from "./ResourceTable";

interface DownloadedLibraryProps {
  groups: GroupSummary[];
}

export function DownloadedLibrary({ groups }: DownloadedLibraryProps) {
  const [kind, setKind] = useState<ResourceKind | "all">("all");
  const [search, setSearch] = useState("");
  const resources = useQuery({
    queryKey: ["downloaded-resources", kind],
    queryFn: () => api.listDownloadedResources(kind === "all" ? undefined : kind)
  });
  const groupNames = useMemo(
    () => new Map(groups.map((group) => [group.id, group.title])),
    [groups]
  );
  const filtered = useMemo(() => {
    const query = search.trim().toLowerCase();
    if (!query) return resources.data ?? [];
    return (resources.data ?? []).filter((item) =>
      `${item.text} ${item.file_name ?? ""} ${item.local_path ?? ""} ${groupNames.get(item.group_id) ?? ""}`
        .toLowerCase()
        .includes(query)
    );
  }, [groupNames, resources.data, search]);

  return (
    <section className="panel resource-panel downloaded-library">
      <div className="resource-header">
        <div><span className="eyebrow">DOWNLOADED LIBRARY</span><h2>已下载内容</h2><p>{filtered.length} 项本地记录 · 点击侧栏可随时返回</p></div>
        <span className="downloaded-header-icon"><DownloadSimple weight="duotone" /></span>
      </div>
      <div className="resource-toolbar">
        <div className="kind-tabs">
          {resourceKinds.map(({ id, label, icon: Icon }) => <button key={id} className={kind === id ? "active" : ""} onClick={() => setKind(id)}><Icon />{label}</button>)}
        </div>
        <label className="search-box"><MagnifyingGlass /><input value={search} onChange={(event) => setSearch(event.target.value)} placeholder="搜索下载记录" /></label>
      </div>
      <div className="resource-scroll">
        {resources.isLoading ? <div className="loading-state"><SpinnerGap className="spin" />读取下载记录…</div> : filtered.length === 0 ? (
          <div className="empty-state compact-empty"><File size={34} weight="duotone" /><h3>还没有已下载内容</h3><p>从群组资源页归档后，记录会显示在这里。</p></div>
        ) : (
          <div className="resource-list">
            {filtered.map((item) => <ResourceRow key={item.id} item={item} groupTitle={groupNames.get(item.group_id)} />)}
          </div>
        )}
      </div>
    </section>
  );
}
