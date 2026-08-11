<p align="center">
  <img src="assets/app-icon.png" width="112" alt="ZephyrTele icon" />
</p>

<h1 align="center">ZephyrTele</h1>

<p align="center">一个本地优先的 Telegram 群组资源整理与下载工具。</p>

<p align="center">
  <a href="https://github.com/1716285375/ZephyrTele/releases"><img src="https://img.shields.io/github/v/release/1716285375/ZephyrTele?display_name=tag&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/1716285375/ZephyrTele/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/1716285375/ZephyrTele/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust_%2B_React-local--first-F26822?style=flat-square" alt="Rust and React" />
</p>

ZephyrTele 使用 Telegram 用户账号建立本地资源索引，让你先浏览、筛选和勾选，再决定下载哪些内容。应用不会默认把整个群组一股脑下载下来。

## 功能

- 按群组同步消息并分类展示文本、图片、视频、音频、语音、GIF、贴纸、文件、链接和投票。
- 逐项勾选资源，或在当前筛选结果中选择前 N 项，准确控制下载内容与数量。
- 下载前同时检查 SQLite 缓存和本地文件：文件仍存在时跳过重复下载，缓存失效时自动修正并重新下载。
- 展示下载队列、进度、跳过数量、失败信息和历史下载统计。
- 支持 Telegram 两步验证、会话持久化和 HTTP/SOCKS 代理配置。
- 使用 Tauri 2 构建 Windows、macOS 与 Linux 桌面安装包。

## 快速开始

准备 Node.js 22、pnpm 10、Rust stable，以及当前系统所需的 [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)。

```bash
pnpm install
pnpm tauri dev
```

首次启动后在“设置”中填写从 [my.telegram.org/apps](https://my.telegram.org/apps) 获取的 API ID 与 API Hash，再连接 Telegram。也可以复制 `.env.example` 为 `.env` 并填写配置；`.env`、会话、数据库和下载内容均已从 Git 排除。

## 使用流程

1. 保存 Telegram API 配置并连接账号。
2. 刷新会话，选择群组并同步消息。
3. 使用类型标签或搜索框缩小范围。
4. 勾选单项、选择当前筛选，或输入数量选择前 N 项。
5. 点击“下载已选”，在下载任务页查看进度和去重结果。

下载内容默认按 `群组/资源类型/文件` 组织；输出目录可在设置中修改。

## 开发与验证

```bash
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```

前端位于 `src/`，Tauri/Rust 核心位于 `src-tauri/src/`。SQLite 访问集中在 `db.rs`，Telegram 会话与同步在 `telegram.rs`，下载和去重逻辑在 `download.rs`。

## 发布

推送 `v*` 标签会触发 `.github/workflows/release.yml`，自动创建 GitHub Release，并上传 Windows、macOS（Intel 与 Apple Silicon）及 Linux 安装包。首个版本为 `v0.0.1`。

> ZephyrTele 与 Telegram 官方无隶属关系。请只下载你有权访问和保存的内容，并遵守所在地区法律及群组规则。
