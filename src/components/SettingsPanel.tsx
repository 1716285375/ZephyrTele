import { Check, Eye, EyeSlash, FloppyDisk, Folder, Key, SpinnerGap, UserCircle } from "@phosphor-icons/react";
import { useEffect, useState } from "react";
import type { AppSettings, AuthState } from "../types";
import { hasTelegramCredentials } from "../lib/settings";

interface SettingsPanelProps {
  settings: AppSettings;
  auth: AuthState;
  saving: boolean;
  onSave: (settings: AppSettings & { api_hash?: string }) => void;
  onLogout: () => void;
}

export function SettingsPanel({ settings, auth, saving, onSave, onLogout }: SettingsPanelProps) {
  const [form, setForm] = useState(settings);
  const [apiHash, setApiHash] = useState("");
  const [showHash, setShowHash] = useState(false);
  const configured = hasTelegramCredentials(settings);
  useEffect(() => setForm(settings), [settings]);

  return (
    <div className="settings-grid">
      <section className="panel settings-card">
        <div className="panel-heading"><div><span className="eyebrow">TELEGRAM API</span><h2>连接配置</h2></div><Key size={24} /></div>
        <p className="section-note">在 my.telegram.org 创建应用后填写。API Hash 保存于系统应用数据目录，不会发送到其他服务。</p>
        <div className="form-grid">
          <label><span>API ID</span><input type="number" value={form.api_id ?? ""} onChange={(event) => setForm({ ...form, api_id: event.target.value ? Number(event.target.value) : null })} placeholder="12345678" /></label>
          <label><span>API Hash {settings.api_hash_set && <em><Check />已保存</em>}</span><div className="password-field"><input type={showHash ? "text" : "password"} value={apiHash} onChange={(event) => setApiHash(event.target.value)} placeholder={settings.api_hash_set ? "留空以保留当前值" : "填写 API Hash"} /><button onClick={() => setShowHash(!showHash)} type="button">{showHash ? <EyeSlash /> : <Eye />}</button></div></label>
          <label className="span-two"><span>SOCKS5 代理</span><input value={form.proxy_url ?? ""} onChange={(event) => setForm({ ...form, proxy_url: event.target.value || null })} placeholder="自动读取系统代理，或填写 socks5://127.0.0.1:7897" /></label>
          <label className="span-two"><span>下载目录</span><div className="input-icon"><Folder /><input value={form.output_dir} onChange={(event) => setForm({ ...form, output_dir: event.target.value })} /></div></label>
          <label><span>并发下载数</span><input type="number" min="1" max="16" value={form.concurrent_downloads} onChange={(event) => setForm({ ...form, concurrent_downloads: Number(event.target.value) })} /></label>
          <label><span>单次同步消息</span><input type="number" min="1" max="10000" value={form.message_batch_size} onChange={(event) => setForm({ ...form, message_batch_size: Number(event.target.value) })} /></label>
          <label><span>跳过大视频阈值（MB）</span><input type="number" min="0" value={form.skip_large_video_mb} onChange={(event) => setForm({ ...form, skip_large_video_mb: Number(event.target.value) })} /></label>
        </div>
        <button className="primary-button save-button" disabled={saving} onClick={() => onSave({ ...form, api_hash: apiHash || undefined })}>{saving ? <SpinnerGap className="spin" /> : <FloppyDisk weight="bold" />}保存设置</button>
      </section>

      <section className="panel account-card">
        <span className={auth.status === "connected" ? "account-orb connected" : "account-orb"}><UserCircle weight="duotone" /></span>
        <span className="eyebrow">ACCOUNT</span>
        <h2>{auth.status === "connected" ? auth.display_name : "未连接 Telegram"}</h2>
        <p>{auth.status === "connected" ? auth.phone ?? "会话已安全保存在本机" : configured ? "API 配置已就绪，可从顶栏连接你的 Telegram 用户账号。" : "请先在左侧填写并保存 API ID 与 API Hash，保存后才能连接 Telegram。"}</p>
        {auth.status === "connected" && <button className="secondary-button danger-text" onClick={onLogout}>退出当前账号</button>}
      </section>
    </div>
  );
}
