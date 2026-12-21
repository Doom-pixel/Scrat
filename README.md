# Scrat

**Stack text and screenshots from any app, then paste it all cleanly into your AI.**

[Download for Windows, macOS or Linux](https://github.com/Doom-pixel/Scrat/releases/latest)

- `Ctrl+Shift+C`: add the selection to your context (hold to capture a screen area)
- `Ctrl+Shift+V`: paste everything, annotated screenshots included
- `Alt+Space`: quick overlay

Your data is stored locally. When you use a cloud model, the content you generate from is sent to that provider.

---

<p align="center">
  <img src="docs/media/logo.svg" alt="" width="72" height="72" />
</p>

<p align="center">
  <strong>Multi-source context collector, annotation editor and AI clipboard — 100% Open Source (AGPLv3) &amp; local-first.</strong>
</p>

<p align="center"><img src="docs/media/badges.svg" alt="" height="22" /></p>

<p align="center">
  <img src="docs/media/hero-workspace.png" alt="Scrat Workspace" width="680" />
</p>

---

**Scrat** eliminates the endless back-and-forth of feeding an AI (personal notes, code snippets, analyses from other AIs, files and annotated screenshots). Silently stack your context from any application, annotate your screenshots, let **Scrat** structure everything through your AI subscription (**CLI**) or your API key (**BYOK**), track your **actual costs per API key and per model**, then paste it all cleanly (images included).

> **Zero server · Local-first · Bilingual FR / EN** — All your data stays local in SQLite and your API keys are stored in your OS's secure keychain (`keyring`).

---

## Usage demos

<table>
  <tr>
    <td align="center" width="50%">
      <strong>Capture, annotation &amp; streaming generation</strong><br /><br />
      <img src="docs/media/demo-workflow.gif" alt="Scrat workflow demo" width="420" /><br />
      <sub><a href="docs/media/demo-workflow.mp4">HD video (MP4)</a></sub>
    </td>
    <td align="center" width="50%">
      <strong>Models, cost tracking &amp; themes</strong><br /><br />
      <img src="docs/media/demo-models-costs.gif" alt="Scrat models and costs demo" width="420" /><br />
      <sub><a href="docs/media/demo-models-costs.mp4">HD video (MP4)</a></sub>
    </td>
  </tr>
</table>

---

## UI overview

<table>
  <tr>
    <td align="center" width="50%">
      <strong>Non-destructive annotation editor</strong><br /><br />
      <img src="docs/media/annotation-editor.png" alt="Annotation editor" width="390" />
    </td>
    <td align="center" width="50%">
      <strong>AI-generated context</strong><br /><br />
      <img src="docs/media/generated-context.png" alt="Generated context" width="390" />
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <strong>Cost tracking (total, API key &amp; model)</strong><br /><br />
      <img src="docs/media/settings-costs.png" alt="Costs per API key and per model" width="390" />
    </td>
    <td align="center" width="50%">
      <strong>Theme &amp; shortcut customization</strong><br /><br />
      <img src="docs/media/settings-themes.png" alt="Settings and themes" width="390" />
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/media/quick-overlay.png" alt="Quick overlay Alt+Space" width="440" />
  <br />
  <sub>Borderless quick overlay triggered anywhere via <code>Alt + Space</code> (configurable).</sub>
</p>

---

## Prompt for AI Agents (Autonomous Installation)

```text
TASK: Install, verify, and build/launch Scrat (Tauri v2 / Rust / React 18 / TypeScript).

PARAMS:
  REPO_URL    = "https://github.com/Doom-pixel/Scrat.git"   # Override if user provides a fork/branch/local path
  INSTALL_DIR = "./Scrat"                                 # Skip clone if already inside a Scrat checkout (package.json + src-tauri/Cargo.toml)
  MODE        = "dev"                                     # "dev" (npm run tauri dev) | "build" (npm run tauri build)

GUARDRAILS:
  - Ask user confirmation before any sudo / admin elevation.
  - Do NOT create, read, print, or commit API keys, .env files, or *.db files.
  - Do NOT push to git or modify source files.
  - On failure, stop immediately and report exact failing command + exit code + stderr.

PROCEDURE:
  1. DETECT_OS & CHECK_TOOLS:
     Check availability of: git, node (>= 20), npm, rustc, cargo.
     Also check OS-native Tauri v2 build deps:
     - Windows: MSVC cl.exe (VS 2022 Build Tools VCTools), WebView2 runtime.
     - macOS: Xcode Command Line Tools (`xcode-select -p`).
     - Linux (Debian/Ubuntu): libwebkit2gtk-4.1-dev, build-essential, pkg-config, libxdo-dev, libxtst-dev, libxi-dev,
       libssl-dev, libayatana-appindicator3-dev, librsvg2-dev, libxcb1-dev, libxrandr-dev, libdbus-1-dev,
       libsecret-1-dev, libpipewire-0.3-dev, libclang-dev.

  2. INSTALL_MISSING (only what is absent):
     - Windows (PowerShell 5.1+ — use `;`, not `&&`):
         winget install -e --id Git.Git
         winget install -e --id OpenJS.NodeJS.LTS
         winget install -e --id Rustlang.Rustup
         winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
         # Prepend Cargo to PATH in every shell session:
         $env:PATH = "$env:USERPROFILE\.cargo\bin;" + $env:PATH
     - macOS:
         xcode-select --install
         brew install node rustup-init && rustup-init -y
     - Linux (Debian/Ubuntu):
         sudo apt-get update && sudo apt-get install -y \
           git curl wget file build-essential pkg-config libwebkit2gtk-4.1-dev libxdo-dev libxtst-dev libxi-dev \
           libssl-dev libayatana-appindicator3-dev librsvg2-dev libxcb1-dev libxrandr-dev libdbus-1-dev \
           libsecret-1-dev libpipewire-0.3-dev libclang-dev
         # Install Node >= 20 LTS if missing, and rustup:
         curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

  3. ACQUIRE_REPO:
     If current dir does not contain `package.json` and `src-tauri/Cargo.toml`:
       git clone "$REPO_URL" "$INSTALL_DIR"
       cd "$INSTALL_DIR"
     Verify expected layout exists: package.json, src/, src-tauri/Cargo.toml, src-tauri/tauri.conf.json.

  4. INSTALL_DEPS:
     npm ci   # fallback: npm install (if lockfile mismatch)

  5. VERIFY_GATES (all must exit 0):
     - npm run typecheck
     - npm test
     - npm run build
     - cd src-tauri && cargo test && cd ..   (PowerShell: Set-Location src-tauri; cargo test; Set-Location ..)

  6. RUN_OR_BUILD:
     - If MODE == "build": run `npm run tauri build` and report installer/binary path under `src-tauri/target/release/bundle/`.
     - If MODE == "dev":   start `npm run tauri dev` (keep running in background) and confirm `scrat` process starts.

OUTPUT_FORMAT:
  - OS & toolchain versions detected/installed
  - Repo path & commit hash (`git rev-parse --short HEAD`)
  - Gate status table: typecheck | vitest | vite build | cargo test
  - Exact launch command or built bundle path
```

---

## Key features

- **Local-first & SQLite:** Baskets, renameable history, templates, settings and usage logs stored locally (`scrat.db`), with a schema ready for future sync (`id` UUID, `created_at`, `updated_at`, `deleted_at`, `sync_version`).
- **Secure OS keychain:** API keys stored exclusively in Windows Credential Manager, macOS Keychain or Linux Secret Service via `keyring`.
- **Native global shortcuts (work everywhere, including inside Scrat):**
  - On **Windows**, non-blocking native keyboard hook `WH_KEYBOARD_LL` (`GetAsyncKeyState`, `LLKHF_INJECTED` filtering, native `SendInput` with `GetClipboardSequenceNumber()` monitoring).
  - On **macOS / Linux**, `rdev` listener + `enigo` simulation.
- **Smart screenshot capture & annotations:**
  - Area selection at exact monitor dimensions (`xcap`), automatically hiding Scrat during capture then restoring it.
  - Built-in Canvas editor: **Arrow**, **Rectangle**, **Inline free text**, **Pencil**, **Highlighter**, **Blur/Redact**, `Ctrl+Z` / `Ctrl+Y`, caption and flat non-destructive PNG export.
- **AI generation & structuring:**
  - Cleaning, deduplication and hierarchical structuring in streaming mode (`Markdown`, `XML`, `JSON`, `Plain text` or free-form format) with instant `Raw` / `Generated context` toggle and immediate stop button (`Stop`).
  - Subtle warning for text-only models or CLI mode when the basket contains screenshots.
- **Built-in cost tracking:**
  - Real `input_tokens` / `output_tokens` counts returned by APIs (`Anthropic`, `Google Gemini`, `Ollama`, `OpenAI-compatible` with `stream_options.include_usage`).
  - Actual OpenRouter cost (`usage.cost`) or estimate via the public USD / 1M tokens pricing table.
  - Summary view **Total cost / This month / Today** + breakdown **per API key / provider** and **per model** + direct display in the sidebar.
- **Modular AI engines + automatic fallback:**
  - **6 local CLI subscriptions:** Claude Code CLI, OpenAI Codex CLI, Gemini CLI, Meta Muse / Muse Code CLI, OpenCode CLI, custom CLI (with dynamic model discovery).
  - **15 API providers (BYOK & Local):** OpenAI, Anthropic, Google Gemini, Meta (Llama API), Mistral AI, xAI (Grok), **DeepSeek** (multimodal vision included + automatic text fallback if a model rejects `image_url`), OpenRouter, Groq, Cerebras, Together AI, Fireworks AI, Ollama (`localhost:11434`), LM Studio (`localhost:1234/v1`), custom OpenAI-compatible endpoint.
- **Botanical Minimal design & FR/EN i18n:**
  - `Dark` mode (default `#131615` + emerald green `#34D399`), `Light` or `System`, with independent primary and secondary color selectors among 6 palettes and live preview.
  - First-run wizard (language, colors, CLI/API connection).

---

## Default global shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl + Shift + C` (short press) | Silently copies (text, code, files or image) to the active context + toast |
| `Ctrl + Shift + C` (long press) | Screen area capture (Scrat masks itself automatically, configurable 300–2000 ms threshold) |
| `Ctrl + Shift + V` | Smart paste (sequential annotated images + generated or raw text) |
| `Alt + Space` *(configurable)* | Open / close the quick overlay |
| `Esc` | Cancel area capture / close the overlay |

---

## Prerequisites & manual build

### Common
- **Node.js** `>= 20` and `npm`
- **Rust** (`rustup`, `rustc`, `cargo`): https://rustup.rs/

### Windows
- **Visual Studio Build Tools** (*Desktop development with C++* workload with Windows SDK)
- **WebView2** (preinstalled on Windows 10/11)

### macOS
- **Xcode Command Line Tools** (`xcode-select --install`)

### Linux (Debian / Ubuntu)
```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file pkg-config \
  libxdo-dev libxtst-dev libxi-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libsecret-1-dev libpipewire-0.3-dev libclang-dev
```

### Commands
```bash
npm install
npm run typecheck
npm test
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev      # Development
npm run tauri build    # Native installer (MSI/NSIS, DMG, AppImage/DEB)
```

---

## Repository architecture

```text
Scrat/
├── .github/
│   ├── ISSUE_TEMPLATE/         # Bug report & feature request templates
│   └── workflows/              # CI (TS/Vitest/Cargo) & cross-platform release
├── docs/media/                 # SVG logo, screenshots & GIF/MP4 demos
├── src/                        # React 18 + TypeScript + Tailwind CSS v4 frontend
│   ├── components/
│   │   ├── annotation/         # Non-destructive HTML5 Canvas editor
│   │   ├── capture/            # Area capture overlay
│   │   ├── common/             # ToastView, ColorThemePicker, ShortcutRecorder
│   │   ├── icons/              # Geometric vector logo (AcornIcon)
│   │   ├── main/               # Sidebar, ContextWorkspace, SettingsPage
│   │   ├── onboarding/         # First-run wizard (FR/EN)
│   │   └── overlay/            # Quick overlay window (Alt + Space)
│   ├── constants/              # APP_NAME, color palettes, engine registry
│   ├── i18n/                   # FR / EN translations
│   ├── lib/                    # Tauri IPC bridge, compiler, vision, cost formatting
│   └── __tests__/              # Vitest unit tests
├── src-tauri/                  # Rust backend (Tauri v2)
│   ├── src/
│   │   ├── ai/                 # CLI streaming, SSE API adapters, pricing, router
│   │   ├── capture.rs          # Screenshot capture (xcap) & Win32 anti-reentrancy focus
│   │   ├── commands.rs         # Tauri IPC commands
│   │   ├── db.rs               # SQLite persistence, migrations & cost aggregations
│   │   ├── icon_gen.rs         # Dynamic icon (window, taskbar, tray)
│   │   ├── keyring_store.rs    # Secure API key storage (OS keychain)
│   │   ├── paste.rs            # SendInput / clipboard polling / sequential paste
│   │   └── shortcuts.rs        # WH_KEYBOARD_LL hook (Win) & rdev fallback
│   ├── capabilities/           # Tauri v2 ACL permissions
│   └── icons/                  # PNG / ICO / Tray icons
├── CONTRIBUTING.md
├── SECURITY.md
├── LICENSE                     # Full GNU AGPLv3 text
└── README.md
```

---

## Contributing & Security

- Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.
- To report a security vulnerability, follow [SECURITY.md](SECURITY.md).

## License

Distributed under the **GNU Affero General Public License v3.0 (AGPLv3)**. See the full text in [LICENSE](LICENSE).
