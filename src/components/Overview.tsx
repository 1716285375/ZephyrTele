import {
  ArrowRight,
  CheckCircle,
  Files,
  HardDrives,
  Images,
  PaperPlaneTilt,
  UsersThree
} from "@phosphor-icons/react";
import { motion } from "motion/react";
import type { DashboardSnapshot, GroupSummary } from "../types";
import { formatDate, initials } from "../lib/format";

interface OverviewProps {
  snapshot: DashboardSnapshot;
  onSelectGroup: (group: GroupSummary) => void;
  onConnect: () => void;
}

export function Overview({ snapshot, onSelectGroup, onConnect }: OverviewProps) {
  const totalResources = Object.values(snapshot.resource_counts).reduce((sum, value) => sum + value, 0);
  const completeTasks = snapshot.tasks.filter((task) => task.status === "completed").length;
  const cards = [
    { label: "已发现群组", value: snapshot.groups.length, icon: UsersThree, tone: "orange" },
    { label: "已索引资源", value: totalResources, icon: Files, tone: "blue" },
    { label: "图片与视频", value: snapshot.resource_counts.photo + snapshot.resource_counts.video, icon: Images, tone: "violet" },
    { label: "完成归档", value: completeTasks, icon: CheckCircle, tone: "green" }
  ];

  return (
    <div className="page-stack">
      {snapshot.auth.status !== "connected" && (
        <section className="welcome-card">
          <div className="welcome-copy">
            <span className="eyebrow">TELEGRAM RESOURCE ARCHIVER</span>
            <h1>把散落在群组里的内容，<br /><em>完整收进自己的资料库。</em></h1>
            <p>连接 Telegram 账号，批量索引消息、照片、视频、音频、文件和链接。支持断点式同步与本地归档。</p>
            <button className="primary-button" onClick={onConnect}>连接 Telegram <ArrowRight weight="bold" /></button>
          </div>
          <div className="hero-visual" aria-hidden="true">
            <span className="hero-ring ring-one" />
            <span className="hero-ring ring-two" />
            <PaperPlaneTilt weight="fill" />
          </div>
        </section>
      )}

      <section className="stat-grid">
        {cards.map((card, index) => (
          <motion.article key={card.label} className="stat-card" initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: index * 0.05 }}>
            <span className={`stat-icon ${card.tone}`}><card.icon size={22} weight="duotone" /></span>
            <div><span>{card.label}</span><strong>{card.value.toLocaleString()}</strong></div>
          </motion.article>
        ))}
      </section>

      <section className="panel">
        <div className="panel-heading"><div><span className="eyebrow">RECENT DIALOGS</span><h2>最近群组</h2></div><HardDrives size={22} /></div>
        {snapshot.groups.length === 0 ? (
          <div className="empty-state"><UsersThree size={36} weight="duotone" /><h3>还没有群组</h3><p>连接账号后刷新会话列表。</p></div>
        ) : (
          <div className="group-grid">
            {snapshot.groups.slice(0, 6).map((group, index) => (
              <motion.button key={group.id} className="group-card" onClick={() => onSelectGroup(group)} initial={{ opacity: 0 }} animate={{ opacity: 1 }} transition={{ delay: index * 0.04 }}>
                <span className={`avatar avatar-${index % 4}`}>{initials(group.title)}</span>
                <span className="group-card-main"><strong>{group.title}</strong><small>{group.username ? `@${group.username}` : group.kind === "channel" ? "频道" : "私有群组"}</small></span>
                <span className="group-card-meta"><small>{formatDate(group.last_message_at)}</small><strong>{group.synced_resources} 项</strong></span>
              </motion.button>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

