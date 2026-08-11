import { CheckCircle, DownloadSimple, SpinnerGap, StopCircle, WarningCircle } from "@phosphor-icons/react";
import type { DownloadTask } from "../types";
import { formatDate } from "../lib/format";

interface TaskListProps {
  tasks: DownloadTask[];
  onCancel: (taskId: string) => void;
}

export function TaskList({ tasks, onCancel }: TaskListProps) {
  return (
    <section className="panel tasks-panel">
      <div className="panel-heading"><div><span className="eyebrow">DOWNLOAD QUEUE</span><h2>下载任务</h2></div><DownloadSimple size={24} /></div>
      {tasks.length === 0 ? (
        <div className="empty-state"><DownloadSimple size={40} weight="duotone" /><h3>队列空闲</h3><p>从群组资源页勾选需要的内容并开始下载。</p></div>
      ) : (
        <div className="task-list">
          {tasks.map((task) => {
            const progress = task.total === 0 ? 100 : Math.round((task.completed / task.total) * 100);
            const active = task.status === "queued" || task.status === "running";
            return (
              <article className="task-row" key={task.id}>
                <span className={`task-status ${task.status}`}>
                  {task.status === "completed" ? <CheckCircle weight="fill" /> : task.status === "failed" ? <WarningCircle weight="fill" /> : active ? <SpinnerGap className="spin" /> : <StopCircle />}
                </span>
                <div className="task-main">
                  <div className="task-title"><strong>{task.title}</strong><span>{task.status} · {task.completed}/{task.total}{task.skipped > 0 ? ` · 跳过 ${task.skipped}` : ""}</span></div>
                  <div className="progress-track"><span style={{ width: `${progress}%` }} /></div>
                  <small>{task.error ?? task.current_file ?? `创建于 ${formatDate(task.created_at)}`}</small>
                </div>
                <strong className="progress-number">{progress}%</strong>
                {active && <button className="icon-button danger" title="取消任务" onClick={() => onCancel(task.id)}><StopCircle /></button>}
              </article>
            );
          })}
        </div>
      )}
    </section>
  );
}
