<p align="center">
  <img src="docs/media/logo.svg" alt="" width="72" height="72" />
</p>

<h1 align="center">Scrat</h1>

<p align="center">
  <strong>Stack text and screenshots from any app, then paste it all cleanly into your AI.</strong>
</p>

<p align="center"><img src="docs/media/badges.svg" alt="" height="22" /></p>

<p align="center">
  <a href="https://github.com/Doom-pixel/Scrat/releases/latest"><strong>Download for Windows, macOS or Linux</strong></a>
</p>

https://github.com/user-attachments/assets/3414741d-8a04-4db4-9e38-42ddb00fe270

## How it works

| Shortcut | Action |
| --- | --- |
| `Ctrl + Shift + C` (short press) | Add the selection (text, code, files or image) to your context |
| `Ctrl + Shift + C` (long press) | Capture a screen area (threshold configurable, 300–2000 ms) |
| `Ctrl + Shift + V` | Paste everything: annotated screenshots, then generated or raw text |
| `Alt + Space` (configurable) | Open or close the quick overlay |
| `Esc` | Cancel a capture or close the overlay |

No more going back and forth to feed your AI notes, code snippets, files and screenshots one by one.

## Features

- **Collect from anywhere** with global shortcuts that also work inside Scrat.
- **Annotate screenshots:** arrow, rectangle, text, pencil, highlighter, blur/redact, captions, undo/redo, flat PNG export.
- **Structure with AI (optional):** cleaning, deduplication and hierarchy, streamed as Markdown, XML, JSON, plain text or free-form. Switch between raw and generated context, or stop at any time.
- **Use your own AI:** a CLI subscription or an API key, with automatic fallback.
- **Track costs:** total, monthly and daily, per API key and per model.
- **Make it yours:** dark, light or system theme, 6 color palettes, French and English, first-run wizard.

## Screenshots

<table>
  <tr>
    <td align="center" width="50%"><strong>Workspace</strong><br /><img src="docs/media/hero-workspace.png" alt="Scrat workspace" width="390" /></td>
    <td align="center" width="50%"><strong>Annotation editor</strong><br /><img src="docs/media/annotation-editor.png" alt="Annotation editor" width="390" /></td>
  </tr>
  <tr>
    <td align="center"><strong>AI-generated context</strong><br /><img src="docs/media/generated-context.png" alt="Generated context" width="390" /></td>
    <td align="center"><strong>Cost tracking</strong><br /><img src="docs/media/settings-costs.png" alt="Costs per API key and model" width="390" /></td>
  </tr>
  <tr>
    <td align="center"><strong>Themes and shortcuts</strong><br /><img src="docs/media/settings-themes.png" alt="Settings and themes" width="390" /></td>
    <td align="center"><strong>Quick overlay</strong><br /><img src="docs/media/quick-overlay.png" alt="Quick overlay" width="390" /></td>
  </tr>
</table>

## Supported AI engines

**CLI subscriptions:** Claude Code, OpenAI Codex, Gemini CLI, Meta Muse / Muse Code, OpenCode, custom CLI (with dynamic model discovery).

**API and local (BYOK):** OpenAI, Anthropic, Google Gemini, Meta (Llama API), Mistral AI, xAI (Grok), DeepSeek, OpenRouter, Groq, Cerebras, Together AI, Fireworks AI, Ollama, LM Studio, any OpenAI-compatible endpoint.

Scrat warns you when the basket contains screenshots and you use a text-only model or CLI mode.

## Privacy

- **Local-first, no Scrat server.** Baskets, history, templates, settings and usage logs are stored in a local SQLite database.
- **API keys** are stored in your OS keychain (Windows Credential Manager, macOS Keychain, Linux Secret Service).
- **Cloud models receive your content.** When you generate with a cloud provider or CLI, the context is sent to it. Use Ollama or LM Studio to keep generation on your machine.

## Build from source

You need [Node.js](https://nodejs.org) 20+ and [Rust](https://rustup.rs/).

<details>
<summary>Platform prerequisites</summary>

- **Windows:** Visual Studio Build Tools (*Desktop development with C++* with Windows SDK) and WebView2 (preinstalled on Windows 10/11)
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Linux (Debian/Ubuntu):**

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file pkg-config \
  libxdo-dev libxtst-dev libxi-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libsecret-1-dev libpipewire-0.3-dev libclang-dev
```

</details>

```bash
git clone https://github.com/Doom-pixel/Scrat.git
cd Scrat
npm install
npm run tauri dev      # Development
npm run tauri build    # Installers (MSI/NSIS, DMG, AppImage/DEB)
```

Checks:

```bash
npm run typecheck
npm test
npm run build
cd src-tauri && cargo test && cd ..
```

<details>
<summary>Let an AI agent install it (copy-paste prompt)</summary>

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

</details>

## Under the hood

Tauri v2, Rust, React 18, TypeScript, Tailwind CSS v4.

<details>
<summary>Architecture and implementation notes</summary>

- **Shortcuts:** native `WH_KEYBOARD_LL` hook on Windows (`GetAsyncKeyState`, `LLKHF_INJECTED` filtering, `SendInput` with `GetClipboardSequenceNumber()` monitoring); `rdev` and `enigo` on macOS and Linux.
- **Capture:** area selection at exact monitor dimensions (`xcap`); Scrat hides itself during capture.
- **Costs:** real token counts from Anthropic, Google Gemini, Ollama and OpenAI-compatible APIs; actual OpenRouter cost or an estimate from a public pricing table.
- **DeepSeek:** multimodal input, with automatic text fallback if a model rejects `image_url`.
- **Database:** schema ready for future sync (`id` UUID, `created_at`, `updated_at`, `deleted_at`, `sync_version`).

```text
Scrat/
├── .github/            # Issue templates, CI and release workflows
├── docs/media/         # Logo, screenshots and demos
├── src/                # React frontend (components, i18n, lib, tests)
└── src-tauri/          # Rust backend (ai, capture, db, keyring, paste, shortcuts)
```

</details>

## Contributing and security

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request. To report a vulnerability, follow [SECURITY.md](SECURITY.md).

## License

[GNU AGPLv3](LICENSE).
