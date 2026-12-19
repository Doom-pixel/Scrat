# Contributing to Scrat

Thank you for helping improve **Scrat**. This project is local-first, privacy-respecting, and licensed under **AGPLv3**.

## Development Setup

### Prerequisites
- **Node.js** `>= 20` and `npm`
- **Rust** (`rustup`, `rustc`, `cargo`)
- Platform build dependencies (see [README.md](README.md))

### Running locally
```bash
npm install
npm run tauri dev
```

### Before opening a pull request
Run all checks locally:
```bash
npm run typecheck
npm test
npm run build
cd src-tauri && cargo test
```

## Guidelines
- **Zero mock data in `src/`:** Empty states must remain clean and honest.
- **No external telemetry or mandatory cloud servers.**
- **Secrets safety:** Store API keys exclusively via the OS keychain (`keyring_store.rs`), never in SQLite, logs, or source files.
- **Bilingual UI:** Add matching French and English strings in `src/i18n/translations.ts`.
- **Clean screenshots & media:** Never include personal paths, usernames, real API keys, or private conversations in PRs or docs.

## License
By contributing, you agree that your contributions will be licensed under the [GNU Affero General Public License v3.0](LICENSE).
