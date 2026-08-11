import { ArrowClockwise, Bell, CloudSlash, PaperPlaneTilt, SpinnerGap } from "@phosphor-icons/react";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useState } from "react";
import { toast, Toaster } from "sonner";
import { LoginDialog } from "./components/LoginDialog";
import { DownloadedLibrary } from "./components/DownloadedLibrary";
import { Sidebar } from "./components/Sidebar";
import { api } from "./platform";
import { useUiStore } from "./store/ui";
import type { AppSettings, AuthState, DashboardSnapshot, DownloadTask } from "./types";
import { hasTelegramCredentials } from "./lib/settings";

const Overview = lazy(() => import("./components/Overview").then((module) => ({ default: module.Overview })));
const ResourceBrowser = lazy(() => import("./components/ResourceBrowser").then((module) => ({ default: module.ResourceBrowser })));
const SettingsPanel = lazy(() => import("./components/SettingsPanel").then((module) => ({ default: module.SettingsPanel })));
const TaskList = lazy(() => import("./components/TaskList").then((module) => ({ default: module.TaskList })));

export default function App() {
  const queryClient = useQueryClient();
  const { page, selectedGroupId, setPage, selectGroup } = useUiStore();
  const [loginOpen, setLoginOpen] = useState(false);
  const snapshotQuery = useQuery({ queryKey: ["snapshot"], queryFn: api.snapshot, refetchInterval: 15_000 });
  const snapshot = snapshotQuery.data;

  const openLogin = () => {
    if (!snapshot || !hasTelegramCredentials(snapshot.settings)) {
      setLoginOpen(false);
      setPage("settings");
      toast.warning("请先填写并保存 Telegram API ID 与 API Hash");
      return;
    }
    setLoginOpen(true);
  };

  const updateAuth = (auth: AuthState) => queryClient.setQueryData<DashboardSnapshot>(["snapshot"], (current) => current ? { ...current, auth } : current);
  const showError = (error: unknown) => toast.error(error instanceof Error ? error.message : String(error));
  const authMutation = useMutation({
    mutationFn: async ({ action, value }: { action: "phone" | "code" | "password"; value: string }) => {
      if (action === "phone") return api.requestLoginCode(value);
      if (action === "code") return api.confirmLogin(value);
      return api.confirmPassword(value);
    },
    onSuccess: (auth) => {
      updateAuth(auth);
      if (auth.status === "connected") { setLoginOpen(false); toast.success("Telegram 已连接"); refreshMutation.mutate(); }
    },
    onError: showError
  });
  const refreshMutation = useMutation({
    mutationFn: api.refreshGroups,
    onSuccess: (data) => { queryClient.setQueryData(["snapshot"], data); toast.success("会话列表已刷新"); },
    onError: showError
  });
  const syncMutation = useMutation({
    mutationFn: ({ groupId, limit }: { groupId: number; limit: number }) => api.syncGroup(groupId, limit),
    onSuccess: (result) => {
      toast.success(`已索引 ${result.imported_messages} 条消息、${result.imported_resources} 项资源`);
      void queryClient.invalidateQueries({ queryKey: ["snapshot"] });
      void queryClient.invalidateQueries({ queryKey: ["resources", result.group_id] });
    },
    onError: showError
  });
  const downloadMutation = useMutation({
    mutationFn: ({ groupId, resourceIds }: { groupId: number; resourceIds: string[] }) => api.startDownload(groupId, resourceIds),
    onSuccess: (task) => {
      queryClient.setQueryData<DashboardSnapshot>(["snapshot"], (current) => current ? { ...current, tasks: [task, ...current.tasks] } : current);
      setPage("tasks");
      toast.success("归档任务已加入队列");
    },
    onError: showError
  });
  const settingsMutation = useMutation({
    mutationFn: api.saveSettings,
    onSuccess: (settings) => {
      queryClient.setQueryData<DashboardSnapshot>(["snapshot"], (current) => current ? { ...current, settings, auth: { status: "disconnected", display_name: null, phone: null, password_hint: null } } : current);
      toast.success("设置已保存");
    },
    onError: showError
  });
  const logoutMutation = useMutation({
    mutationFn: api.logout,
    onSuccess: (auth) => { updateAuth(auth); toast.success("已退出 Telegram"); },
    onError: showError
  });

  useEffect(() => {
    let unsubscribe: (() => void) | undefined;
    void api.onTaskProgress((task: DownloadTask) => {
      queryClient.setQueryData<DashboardSnapshot>(["snapshot"], (current) => {
        if (!current) return current;
        const tasks = current.tasks.some((item) => item.id === task.id) ? current.tasks.map((item) => item.id === task.id ? task : item) : [task, ...current.tasks];
        return { ...current, tasks };
      });
      if (task.status === "completed") {
        toast.success(`${task.title} 已完成`);
        void queryClient.invalidateQueries({ queryKey: ["snapshot"] });
        void queryClient.invalidateQueries({ queryKey: ["downloaded-resources"] });
      }
      if (task.status === "failed") toast.error(task.error ?? `${task.title} 失败`);
    }).then((unlisten) => { unsubscribe = unlisten; });
    return () => unsubscribe?.();
  }, [queryClient]);

  const activeTasks = useMemo(() => snapshot?.tasks.filter((task) => task.status === "queued" || task.status === "running").length ?? 0, [snapshot?.tasks]);

  if (snapshotQuery.isLoading) return <div className="app-loading"><span className="brand-mark"><PaperPlaneTilt weight="fill" /></span><SpinnerGap className="spin" /><p>正在打开本地资料库…</p></div>;
  if (!snapshot) return <div className="app-loading error"><CloudSlash size={42} /><h2>无法启动 ZephyrTele</h2><p>{String(snapshotQuery.error)}</p><button className="primary-button" onClick={() => snapshotQuery.refetch()}>重试</button></div>;

  const title = page === "overview" ? "工作台" : page === "groups" ? "群组资源" : page === "downloads" ? "已下载内容" : page === "tasks" ? "下载任务" : "设置";
  const libraryPage = page === "groups" || page === "downloads";
  return (
    <div className="app-shell">
      <Sidebar page={page} taskCount={activeTasks} downloadedCounts={snapshot.downloaded_counts} onNavigate={setPage} />
      <main className="main-area">
        <header className="topbar">
          <div><span className="eyebrow">ZEPHYRTELE</span><h1>{title}</h1></div>
          <div className="top-actions">
            {!api.isDesktop() && <span className="preview-pill"><CloudSlash />浏览器预览</span>}
            {snapshot.auth.status === "connected" && <button className="icon-button" title="刷新群组" onClick={() => refreshMutation.mutate()} disabled={refreshMutation.isPending}>{refreshMutation.isPending ? <SpinnerGap className="spin" /> : <ArrowClockwise />}</button>}
            <button className="icon-button"><Bell /></button>
            <button className={snapshot.auth.status === "connected" ? "account-button connected" : "account-button"} onClick={() => snapshot.auth.status === "connected" ? setPage("settings") : openLogin()}>
              <span>{snapshot.auth.status === "connected" ? (snapshot.auth.display_name?.slice(0, 1) ?? "T") : <PaperPlaneTilt weight="fill" />}</span>
              <div><strong>{snapshot.auth.status === "connected" ? snapshot.auth.display_name : "连接 Telegram"}</strong><small>{snapshot.auth.status === "connected" ? "已安全连接" : "开始同步"}</small></div>
            </button>
          </div>
        </header>
        <div className={libraryPage ? "content-area library-page" : "content-area"}>
          <Suspense fallback={<div className="loading-state"><SpinnerGap className="spin" />加载页面…</div>}>
            {page === "overview" && <Overview snapshot={snapshot} onSelectGroup={(group) => selectGroup(group.id)} onConnect={openLogin} />}
            {page === "groups" && <ResourceBrowser groups={snapshot.groups} selectedId={selectedGroupId} onSelect={selectGroup} syncing={syncMutation.isPending} downloading={downloadMutation.isPending} onSync={(groupId) => syncMutation.mutate({ groupId, limit: snapshot.settings.message_batch_size })} onDownload={(groupId, resourceIds) => downloadMutation.mutate({ groupId, resourceIds })} />}
            {page === "downloads" && <DownloadedLibrary groups={snapshot.groups} />}
            {page === "tasks" && <TaskList tasks={snapshot.tasks} onCancel={(taskId) => api.cancelTask(taskId).catch(showError)} />}
            {page === "settings" && <SettingsPanel settings={snapshot.settings} auth={snapshot.auth} saving={settingsMutation.isPending} onSave={(settings: AppSettings & { api_hash?: string }) => settingsMutation.mutate(settings)} onLogout={() => logoutMutation.mutate()} />}
          </Suspense>
        </div>
      </main>
      {loginOpen && <LoginDialog auth={snapshot.auth} busy={authMutation.isPending} onClose={() => setLoginOpen(false)} onPhone={(value) => authMutation.mutate({ action: "phone", value })} onCode={(value) => authMutation.mutate({ action: "code", value })} onPassword={(value) => authMutation.mutate({ action: "password", value })} />}
      <Toaster richColors position="bottom-right" />
    </div>
  );
}
