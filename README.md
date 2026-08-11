<p align="center">
  <img src="assets/app-icon.png" width="104" alt="ZephyrTele 图标" />
</p>

<h1 align="center">ZephyrTele</h1>

<p align="center">本地优先的 Telegram 群组资源整理与下载工具。</p>

<p align="center">
  简体中文 · <a href="README_EN.md">English</a>
</p>

<p align="center">
  <a href="https://github.com/1716285375/ZephyrTele/releases"><img src="https://img.shields.io/github/v/release/1716285375/ZephyrTele?display_name=tag&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/1716285375/ZephyrTele/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/1716285375/ZephyrTele/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust_%2B_React-local--first-F26822?style=flat-square" alt="Rust and React" />
</p>

ZephyrTele 在本机索引 Telegram 群组资源，支持筛选后逐项或定量下载，并自动避开重复文件。

## 应用界面

<p align="center">
  <img src="assets/ZephyrTele.jpg" width="100%" alt="ZephyrTele 应用界面" />
</p>

<p align="center">
  <a href="assets/ZephyrTele-demo.mp4"><strong>▶ 观看 14 秒演示视频</strong></a>
</p>

## 核心功能

- **按需下载** — 单项勾选、选择当前筛选结果，或选择前 N 项。
- **资源归类** — 统一浏览文本、图片、视频、音频、贴纸、文件、链接与投票。
- **双重去重** — 同时校验 SQLite 缓存和本地文件，自动修正失效记录。
- **任务追踪** — 查看进度、跳过数量、错误信息和历史下载统计。
- **可靠连接** — 支持两步验证、会话持久化与 SOCKS5 代理。

## 开始使用

1. 从 [Releases](https://github.com/1716285375/ZephyrTele/releases) 下载 Windows、macOS、Linux 或 Android 安装包。
2. 在“设置”中填写从 [my.telegram.org/apps](https://my.telegram.org/apps) 获取的 API ID 与 API Hash。
3. 连接账号、同步群组，选择需要的资源并开始下载。

下载内容按 `群组/资源类型/文件` 整理，输出目录可在设置中修改。配置、会话、数据库和下载内容只保存在本机。

## 本地开发

需要 Node.js 22、pnpm 10、Rust stable，以及对应系统的 [Tauri 环境依赖](https://v2.tauri.app/start/prerequisites/)。

```bash
pnpm install
pnpm tauri dev
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
```

前端位于 `src/`，Rust/Tauri 核心位于 `src-tauri/src/`。完整贡献规范见 [AGENTS.md](AGENTS.md)。

> ZephyrTele 与 Telegram 官方无隶属关系。请只保存你有权访问的内容，并遵守所在地区法律及群组规则。
