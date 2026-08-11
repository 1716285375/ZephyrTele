import { ArrowLeft, Key, LockKey, PaperPlaneTilt, SpinnerGap, X } from "@phosphor-icons/react";
import { FormEvent, useEffect, useState } from "react";
import type { AuthState } from "../types";

interface LoginDialogProps {
  auth: AuthState;
  busy: boolean;
  onClose: () => void;
  onPhone: (phone: string) => void;
  onCode: (code: string) => void;
  onPassword: (password: string) => void;
}

export function LoginDialog({ auth, busy, onClose, onPhone, onCode, onPassword }: LoginDialogProps) {
  const [phone, setPhone] = useState(auth.phone ?? "");
  const [code, setCode] = useState("");
  const [password, setPassword] = useState("");
  useEffect(() => { if (auth.phone) setPhone(auth.phone); }, [auth.phone]);

  const step = auth.status === "code_required" ? "code" : auth.status === "password_required" ? "password" : "phone";
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (step === "phone") onPhone(phone);
    if (step === "code") onCode(code);
    if (step === "password") onPassword(password);
  };

  return (
    <div className="modal-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) onClose(); }}>
      <div className="login-dialog" role="dialog" aria-modal="true" aria-label="连接 Telegram">
        <button className="modal-close" onClick={onClose}><X /></button>
        <span className="login-mark">{step === "password" ? <LockKey weight="duotone" /> : <PaperPlaneTilt weight="fill" />}</span>
        <span className="eyebrow">SECURE SIGN IN</span>
        <h2>{step === "phone" ? "连接 Telegram" : step === "code" ? "输入验证码" : "两步验证"}</h2>
        <p>{step === "phone" ? "使用国际格式手机号登录。验证码由 Telegram 官方发送。" : step === "code" ? `验证码已发送至 ${phone}` : `输入云密码${auth.password_hint ? `（提示：${auth.password_hint}）` : ""}`}</p>
        <form onSubmit={submit}>
          {step === "phone" && <label><span>手机号</span><div className="input-icon"><PaperPlaneTilt /><input autoFocus value={phone} onChange={(event) => setPhone(event.target.value)} placeholder="+86 138 0000 0000" /></div></label>}
          {step === "code" && <label><span>验证码</span><div className="input-icon"><Key /><input autoFocus inputMode="numeric" value={code} onChange={(event) => setCode(event.target.value)} placeholder="12345" /></div></label>}
          {step === "password" && <label><span>云密码</span><div className="input-icon"><LockKey /><input autoFocus type="password" value={password} onChange={(event) => setPassword(event.target.value)} placeholder="Telegram 两步验证密码" /></div></label>}
          <button className="primary-button full" disabled={busy || (step === "phone" ? !phone.trim() : step === "code" ? !code.trim() : !password)}>{busy ? <SpinnerGap className="spin" /> : null}{step === "phone" ? "发送验证码" : "继续"}</button>
        </form>
        {step !== "phone" && <button className="text-button" onClick={onClose}><ArrowLeft />稍后继续</button>}
        <small className="privacy-note">登录凭证和会话仅保存在本机应用数据目录。</small>
      </div>
    </div>
  );
}

