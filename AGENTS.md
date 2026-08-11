# Repository Guidelines

## Project Structure & Module Organization

The repository contains a Tauri 2 desktop application with a React frontend and Rust backend:

- `src/`: React/TypeScript UI: routes, reusable components, platform adapters, and stores.
- `src-tauri/src/`: Rust application core. Keep Tauri IPC handlers in `commands/`, Telegram integration in `tg/`, download orchestration in `engine/`, and SQLite access in `db/`.
- `server/`: optional axum web service.
- Keep Rust unit tests beside modules and integration tests in `src-tauri/tests/`. Put frontend tests beside components as `*.test.ts(x)`.

## Build, Test, and Development Commands

Use these commands from the repository root:

- `pnpm install`: install frontend dependencies (Node 22 is recommended).
- `pnpm tauri dev`: run the desktop app in development.
- `pnpm tauri build`: create a desktop release bundle.
- `cargo test --manifest-path src-tauri/Cargo.toml`: run Rust tests.
- `cargo fmt --all -- --check`: verify Rust formatting.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings`: lint Rust code.

Mobile development uses `pnpm tauri ios dev` on macOS or `pnpm tauri android dev` with Android NDK r26.

## Coding Style & Naming Conventions

Use standard `rustfmt` output and four-space Rust indentation. Name Rust modules and functions `snake_case`, types and traits `PascalCase`, and constants `SCREAMING_SNAKE_CASE`. Use two-space indentation in TypeScript/TSX; name React components `PascalCase.tsx`, hooks `useThing.ts`, and utilities `kebab-case.ts`. Keep platform-specific behavior behind `src/platform/` adapters and preserve `snake_case` IPC payload fields shared with Serde.

## Testing Guidelines

Add focused tests with every behavior change. Cover resource classification, pause/resume, deduplication, database queries, and adapter parity. Name tests by behavior, for example `classifies_voice_document`. Before a PR, run formatting, Clippy, Rust tests, and the frontend test script defined in `package.json`.

## Commit & Pull Request Guidelines

Use concise Conventional Commit subjects such as `feat(engine): add resumable downloads`. PRs should explain scope, testing, configuration or schema changes, and linked issues. Include screenshots for UI changes and note platform validation.

## Security & Configuration

Treat `.env` values (`API_ID`, `API_HASH`, and `TELEGRAM_BOT_TOKEN`) as secrets. Never commit live credentials, Telegram sessions, local databases, or downloaded user content. Add a sanitized `.env.example` when configuration scaffolding is introduced.
