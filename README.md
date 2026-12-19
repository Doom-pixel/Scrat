<p align="center">
  <img src="docs/media/logo.svg" alt="" width="72" height="72" />
</p>

<h1 align="center">Scrat</h1>

<p align="center">
  <strong>Collecteur de contexte multi-sources, éditeur d'annotations et tampon IA 100 % Open Source (AGPLv3) &amp; local-first.</strong>
</p>

<p align="center"><img src="docs/media/badges.svg" alt="" height="22" /></p>

<p align="center">
  <img src="docs/media/hero-workspace.png" alt="Scrat Workspace" width="680" />
</p>

---

**Scrat** supprime les allers-retours incessants pour nourrir une IA (notes personnelles, extraits de code, analyses d'autres IA, fichiers et captures d'écran annotées). Empilez silencieusement votre contexte depuis n'importe quelle application, annotez vos captures, laissez **Scrat** structurer l'ensemble via votre abonnement IA (**CLI**) ou votre clé API (**BYOK**), suivez vos **coûts réels par clé API et par modèle**, puis collez le tout proprement (images incluses).

> **Zero server · Local-first · Bilingual FR / EN** — Toutes vos données restent en local dans SQLite et vos clés API sont stockées dans le trousseau sécurisé de votre OS (`keyring`).

---

## Démos d'usage

<table>
  <tr>
    <td align="center" width="50%">
      <strong>Collecte, annotation &amp; génération en streaming</strong><br /><br />
      <img src="docs/media/demo-workflow.gif" alt="Démo workflow Scrat" width="420" /><br />
      <sub><a href="docs/media/demo-workflow.mp4">Vidéo HD (MP4)</a></sub>
    </td>
    <td align="center" width="50%">
      <strong>Modèles, suivi des coûts &amp; thèmes</strong><br /><br />
      <img src="docs/media/demo-models-costs.gif" alt="Démo modèles et coûts Scrat" width="420" /><br />
      <sub><a href="docs/media/demo-models-costs.mp4">Vidéo HD (MP4)</a></sub>
    </td>
  </tr>
</table>

---

## Aperçu de l'interface

<table>
  <tr>
    <td align="center" width="50%">
      <strong>Éditeur d'annotations non destructif</strong><br /><br />
      <img src="docs/media/annotation-editor.png" alt="Éditeur d'annotations" width="390" />
    </td>
    <td align="center" width="50%">
      <strong>Contexte généré par l'IA</strong><br /><br />
      <img src="docs/media/generated-context.png" alt="Contexte généré" width="390" />
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <strong>Suivi des coûts (total, clé API &amp; modèle)</strong><br /><br />
      <img src="docs/media/settings-costs.png" alt="Coûts par clé API et par modèle" width="390" />
    </td>
    <td align="center" width="50%">
      <strong>Personnalisation des thèmes &amp; raccourcis</strong><br /><br />
      <img src="docs/media/settings-themes.png" alt="Paramètres et thèmes" width="390" />
    </td>
  </tr>
</table>

<p align="center">
  <img src="docs/media/quick-overlay.png" alt="Overlay rapide Alt+Space" width="440" />
  <br />
  <sub>Overlay rapide sans bordure déclenché partout via <code>Alt + Space</code> (configurable).</sub>
</p>

---

## Prompt pour Agent IA (Installation autonome)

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

## Fonctionnalités clés

- **Local-first & SQLite :** Paniers, historique renommable, templates, paramètres et journaux d'usage enregistrés localement (`scrat.db`), schéma prêt pour une future synchronisation (`id` UUID, `created_at`, `updated_at`, `deleted_at`, `sync_version`).
- **Trousseau OS sécurisé :** Clés API stockées exclusivement dans Windows Credential Manager, macOS Keychain ou Linux Secret Service via `keyring`.
- **Raccourcis globaux natifs (fonctionnent partout, y compris dans Scrat) :**
  - Sur **Windows**, hook clavier natif `WH_KEYBOARD_LL` non bloquant (`GetAsyncKeyState`, filtrage `LLKHF_INJECTED`, `SendInput` natif avec surveillance de `GetClipboardSequenceNumber()`).
  - Sur **macOS / Linux**, listener `rdev` + simulation `enigo`.
- **Capture d'écran intelligente & annotations :**
  - Sélection de zone aux dimensions exactes du moniteur (`xcap`), masquage automatique de Scrat pendant la prise de vue puis restauration.
  - Éditeur Canvas intégré : **Flèche**, **Cadre**, **Texte libre inline**, **Crayon**, **Surligneur**, **Floutage/Masquage**, `Ctrl+Z` / `Ctrl+Y`, légende et export PNG aplati non destructif.
- **Génération & structuration IA :**
  - Nettoyage, déduplication et hiérarchisation en streaming (`Markdown`, `XML`, `JSON`, `Texte brut` ou format libre) avec bascule instantanée `Brut` / `Contexte généré` et bouton d'arrêt immédiat (`Arrêter`).
  - Avertissement discret pour les modèles texte pur ou le mode CLI lorsque le panier contient des captures.
- **Suivi des coûts intégré :**
  - Comptage réel `input_tokens` / `output_tokens` renvoyé par les API (`Anthropic`, `Google Gemini`, `Ollama`, `OpenAI-compatible` avec `stream_options.include_usage`).
  - Coût réel OpenRouter (`usage.cost`) ou estimation via la grille publique USD / 1M tokens.
  - Vue synthétique **Coût total / Ce mois-ci / Aujourd'hui** + ventilation **par clé API / fournisseur** et **par modèle** + affichage direct dans la barre latérale.
- **Moteurs IA modulaires + Fallback automatique :**
  - **6 abonnements CLI locaux :** Claude Code CLI, OpenAI Codex CLI, Gemini CLI, Meta Muse / Muse Code CLI, OpenCode CLI, CLI personnalisé (avec découverte dynamique des modèles).
  - **15 fournisseurs API (BYOK & Locaux) :** OpenAI, Anthropic, Google Gemini, Meta (Llama API), Mistral AI, xAI (Grok), **DeepSeek** (vision multimodale incluse + fallback texte automatique si un modèle refuse `image_url`), OpenRouter, Groq, Cerebras, Together AI, Fireworks AI, Ollama (`localhost:11434`), LM Studio (`localhost:1234/v1`), Endpoint OpenAI-compatible personnalisé.
- **Design Botanical Minimal & i18n FR/EN :**
  - Mode `Sombre` (défaut `#131615` + vert émeraude `#34D399`), `Clair` ou `Système`, avec sélecteur indépendant de couleurs primaire et secondaire parmi 6 palettes et aperçu en direct.
  - Assistant de première ouverture (langue, couleurs, connexion CLI/API).

---

## Raccourcis globaux par défaut

| Raccourci | Action |
| --- | --- |
| `Ctrl + Shift + C` (appui court) | Copie silencieuse (texte, code, fichiers ou image) vers le contexte actif + toast |
| `Ctrl + Shift + C` (appui long) | Capture de zone d'écran (masque Scrat automatiquement, seuil configurable 300–2000 ms) |
| `Ctrl + Shift + V` | Collage intelligent (images annotées séquentielles + texte généré ou brut) |
| `Alt + Space` *(configurable)* | Ouvrir / fermer l'Overlay rapide |
| `Échap` | Annuler la capture de zone / fermer l'overlay |

---

## Prérequis & Compilation manuelle

### Communs
- **Node.js** `>= 20` et `npm`
- **Rust** (`rustup`, `rustc`, `cargo`) : https://rustup.rs/

### Windows
- **Visual Studio Build Tools** (charge de travail *Développement Desktop en C++* avec Windows SDK)
- **WebView2** (préinstallé sur Windows 10/11)

### macOS
- **Xcode Command Line Tools** (`xcode-select --install`)

### Linux (Debian / Ubuntu)
```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file pkg-config \
  libxdo-dev libxtst-dev libxi-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
  libxcb1-dev libxrandr-dev libdbus-1-dev libsecret-1-dev libpipewire-0.3-dev libclang-dev
```

### Commandes
```bash
npm install
npm run typecheck
npm test
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev      # Développement
npm run tauri build    # Installeur natif (MSI/NSIS, DMG, AppImage/DEB)
```

---

## Architecture du dépôt

```text
Scrat/
├── .github/
│   ├── ISSUE_TEMPLATE/         # Modèles bug & feature request
│   └── workflows/              # CI (TS/Vitest/Cargo) & Release cross-platform
├── docs/media/                 # Logo SVG, screenshots & démos GIF/MP4
├── src/                        # Frontend React 18 + TypeScript + Tailwind CSS v4
│   ├── components/
│   │   ├── annotation/         # Éditeur Canvas HTML5 non destructif
│   │   ├── capture/            # Overlay de capture de zone
│   │   ├── common/             # ToastView, ColorThemePicker, ShortcutRecorder
│   │   ├── icons/              # Logo vectoriel géométrique (AcornIcon)
│   │   ├── main/               # Sidebar, ContextWorkspace, SettingsPage
│   │   ├── onboarding/         # Assistant de première ouverture (FR/EN)
│   │   └── overlay/            # Fenêtre Overlay rapide (Alt + Space)
│   ├── constants/              # APP_NAME, palettes de couleurs, registre moteurs
│   ├── i18n/                   # Traductions FR / EN
│   ├── lib/                    # Pont Tauri IPC, compilateur, vision, formatage coûts
│   └── __tests__/              # Tests unitaires Vitest
├── src-tauri/                  # Backend Rust (Tauri v2)
│   ├── src/
│   │   ├── ai/                 # CLI streaming, adaptateurs API SSE, pricing, routeur
│   │   ├── capture.rs          # Capture d'écran (xcap) & focus Win32 anti-réentrance
│   │   ├── commands.rs         # Commandes Tauri IPC
│   │   ├── db.rs               # Persistance SQLite, migrations & agrégations de coûts
│   │   ├── icon_gen.rs         # Icône dynamique (fenêtre, barre des tâches, tray)
│   │   ├── keyring_store.rs    # Stockage sécurisé des clés API (OS keychain)
│   │   ├── paste.rs            # SendInput / clipboard polling / collage séquentiel
│   │   └── shortcuts.rs        # Hook WH_KEYBOARD_LL (Win) & fallback rdev
│   ├── capabilities/           # Permissions Tauri v2 ACL
│   └── icons/                  # Icônes PNG / ICO / Tray
├── CONTRIBUTING.md
├── SECURITY.md
├── LICENSE                     # Texte complet GNU AGPLv3
└── README.md
```

---

## Contribuer & Sécurité

- Consultez [CONTRIBUTING.md](CONTRIBUTING.md) avant d'ouvrir une pull request.
- Pour signaler une vulnérabilité de sécurité, suivez [SECURITY.md](SECURITY.md).

## Licence

Distribué sous licence **GNU Affero General Public License v3.0 (AGPLv3)**. Voir le texte complet dans [LICENSE](LICENSE).
