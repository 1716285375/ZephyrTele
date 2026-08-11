<p align="center">
  <img src="assets/app-icon.png" width="104" alt="ZephyrTele icon" />
</p>

<h1 align="center">ZephyrTele</h1>

<p align="center">A local-first Telegram group resource organizer and downloader.</p>

<p align="center">
  <a href="README.md">简体中文</a> · English
</p>

<p align="center">
  <a href="https://github.com/1716285375/ZephyrTele/releases"><img src="https://img.shields.io/github/v/release/1716285375/ZephyrTele?display_name=tag&style=flat-square" alt="Release" /></a>
  <a href="https://github.com/1716285375/ZephyrTele/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/1716285375/ZephyrTele/ci.yml?branch=main&style=flat-square&label=CI" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Rust_%2B_React-local--first-F26822?style=flat-square" alt="Rust and React" />
</p>

ZephyrTele indexes Telegram group resources locally, lets you download selected or limited results, and avoids duplicate files automatically.

## App Preview

<p align="center">
  <img src="assets/ZephyrTele.jpg" width="100%" alt="ZephyrTele application interface" />
</p>

<p align="center">
  <a href="assets/ZephyrTele-demo.mp4"><strong>▶ Watch the 14-second demo</strong></a>
</p>

## Highlights

- **Selective downloads** — Pick individual items, the current filter, or the first N results.
- **Resource library** — Browse text, images, videos, audio, stickers, files, links, and polls.
- **Dual deduplication** — Validate both SQLite records and local files, repairing stale cache entries automatically.
- **Visible tasks** — Track progress, skipped items, errors, and download history.
- **Reliable access** — Supports 2FA, persistent sessions, and SOCKS5 proxies.

## Getting Started

1. Download the Windows, macOS, Linux, or Android package from [Releases](https://github.com/1716285375/ZephyrTele/releases).
2. Enter the API ID and API Hash created at [my.telegram.org/apps](https://my.telegram.org/apps) in Settings.
3. Connect your account, sync a group, select resources, and start downloading.

Downloads are organized as `group/resource-type/file`. Settings, sessions, databases, and downloaded content stay on your device.

## Development

Install Node.js 22, pnpm 10, Rust stable, and the platform-specific [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
pnpm install
pnpm tauri dev
pnpm test
cargo test --manifest-path src-tauri/Cargo.toml
```

The frontend lives in `src/`; the Rust/Tauri core lives in `src-tauri/src/`. See [AGENTS.md](AGENTS.md) for contributor guidance.

> ZephyrTele is not affiliated with Telegram. Only save content you are authorized to access and follow applicable laws and group rules.
