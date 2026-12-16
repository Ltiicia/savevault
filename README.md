# SaveVault

**Local-first desktop folder sync & automated cloud backup manager for Linux built with Tauri v2, Rust, and Next.js.**

[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Next.js](https://img.shields.io/badge/Next.js-App%20Router-000000?style=flat-square&logo=nextdotjs&logoColor=white)](https://nextjs.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-Strict-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![Linux Wayland](https://img.shields.io/badge/Linux-Fedora%20%2F%20Wayland-51A2DA?style=flat-square&logo=fedora&logoColor=white)](https://fedoraproject.org/)
[![rclone](https://img.shields.io/badge/Sync-rclone-3B82F6?style=flat-square)](https://rclone.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-59D499?style=flat-square)](./LICENSE)

![SaveVault Dashboard Preview](docs/assets/dashboard-preview.png)

---

## Overview

**SaveVault** is a lightweight, native Linux desktop application designed to monitor local directories and automate versioned cloud backups via `rclone`—without Electron overhead or vendor lock-in. Each monitored profile can track multiple local paths simultaneously, verify cloud integrity without downloading files, stream real-time transfer progress, and restore snapshots safely.

## Key Use Cases

- **Active Engineering & Research Projects:** Continuous background backup of unpushed local experiments, datasets, or workspace artifacts.
- **Dotfiles & Local Configuration:** Versioned snapshots of editor configs, shell profiles, and local tool settings.
- **Creative & Media Assets:** Non-destructive cloud syncing with timestamped history (`--backup-dir`) before overwriting remote files.
- **Game Saves & Profiles:** Optional one-click discovery via `ludusavi` and optional cover lookup for game save directories.

---

## Engineering & Architecture Highlights

- **Hybrid Native Architecture:** Asynchronous Rust core (`tokio`) paired with a Next.js App Router static export (`output: "export"`) communicating over strictly typed Tauri IPC commands wrapped in a uniform `ApiResponse<T>` envelope.
- **Debounced File System Watcher (5s):** Recursive directory monitoring via `notify` routed through a `tokio::select!` coordinator with per-profile cancellable 5-second timers, coalescing burst disk writes before triggering cloud sync and supporting live reloads on profile edits.
- **Real-Time Progress Streaming:** Concurrent `stdout`/`stderr` pipe draining (`tokio::join!`) on `rclone copy --stats 400ms --use-json-log`, parsing JSON stats frames and emitting `savevault://sync-progress` events (percentage, transfer speed, ETA, active file, and batch index) to both the global header bar and inline profile cards.
- **5-State Cloud Integrity Classification:** Combines `rclone lsjson --recursive --files-only`, `rclone check`, and newest `ModTime` comparison—without downloading remote payloads—to classify each multi-path profile as `SYNCED`, `PENDING`, `CLOUD_NEWER`, `UNTRACKED`, or `ERROR`.
- **Concurrency Control, Atomic Persistence & Safe Rollbacks:**
  - `in_flight_games` lock prevents overlapping sync/check/restore runs on the same profile.
  - `suppressed_games` cooldown lock prevents the file watcher from re-uploading files right after a cloud restore.
  - Atomic writes (`config.json.tmp` + `fs::rename`) protect `~/.config/savevault/config.json`.
  - Pre-restore recursive local snapshots (`~/.local/share/savevault/local-backups/`) and remote `--backup-dir` timestamped history prevent accidental data loss.
- **Linux / GNOME / Wayland Integration:**
  - Background System Tray via GNOME AppIndicator (`Abrir Painel`, `Sincronizar Tudo Agora`, dynamic `Pausar/Retomar Sync Automático`, `Sair`) with close-to-tray lifecycle.
  - Native desktop notifications (`tauri-plugin-notification`) for automated sync completion/errors.
  - Automatic `WEBKIT_DISABLE_DMABUF_RENDERER=1` fallback in `main.rs` for smooth WebKitGTK rendering on Wayland + NVIDIA GPUs.
  - Native `.rpm` packaging (`npm run tauri build -- --bundles rpm`).

---

## Project Structure

```text
SavesManager/
├── .githooks/
│   └── pre-commit                 # Secret & hardcoded local path commit guard
├── docs/
│   ├── assets/                    # UI screenshots and visual documentation assets
│   ├── ARCHITECTURE.md            # Layered architecture & sync state machine details
│   └── FEDORA_SETUP.md            # Fedora 44 dependencies, rclone setup & RPM guide
├── src/
│   ├── app/                       # Next.js App Router shell (globals.css, layout, page)
│   ├── components/                # Stateless UI components, dialogs, logs drawer & cards
│   ├── domain/                    # Strict TypeScript domain contracts (zero `any`)
│   ├── hooks/                     # Reactive state & Tauri event listeners (useSaveVault)
│   ├── lib/                       # Formatting & Tailwind class utilities
│   └── services/                  # Typed Tauri IPC, file dialog & asset protocol bridge
└── src-tauri/
    ├── capabilities/              # Scoped Tauri v2 desktop permissions
    ├── src/
    │   ├── application/           # AppState, service orchestration, tray & IPC commands
    │   ├── domain/                # Immutable Rust models & ApiResponse<T> envelope
    │   ├── infrastructure/        # Atomic JSON storage, rclone streamer, notify watcher
    │   ├── lib.rs                 # Tauri builder, plugins & window lifecycle wiring
    │   └── main.rs                # Entry point with Wayland/NVIDIA DMA-BUF mitigation
    ├── Cargo.toml
    └── tauri.conf.json            # Static export config, restricted assetProtocol & RPM bundle
```

---

## Prerequisites

1. **System packages (Fedora 44):**
   ```bash
   sudo dnf install -y \
     webkit2gtk4.1-devel openssl-devel curl wget file \
     libappindicator-gtk3-devel librsvg2-devel gtk3-devel patchelf rclone
   ```
2. **GNOME Tray Support (Wayland):**
   ```bash
   sudo dnf install -y gnome-shell-extension-appindicator
   ```
3. **Rust & Node.js:**
   - Rust (`rustup`, stable toolchain)
   - Node.js 20+ & `npm`
4. **Configured `rclone` remote:**
   ```bash
   rclone config
   rclone mkdir gdrive:GameSaves
   ```

---

## Installation & Build

```bash
git clone git@github.com:Ltiicia/savevault.git
cd savevault
git config core.hooksPath .githooks

npm install
npm run typecheck
npm run build
```

### Run in Development

```bash
npm run tauri dev
```

### Build Native Fedora `.rpm` Package

```bash
npm run tauri build -- --bundles rpm
sudo dnf install ./src-tauri/target/release/bundle/rpm/SaveVault-0.1.0-1.x86_64.rpm
```

---

## Security

- **Restricted Asset Scope:** `tauri.conf.json` enforces explicit `assetProtocol.scope` deny rules on `$HOME/.ssh/**`, `$HOME/.gnupg/**`, and `$HOME/.config/**` with `requireLiteralLeadingDot: true`.
- **Pre-Commit Secret Guard:** `.githooks/pre-commit` blocks accidental commits of remote sync configs, private keys, OAuth tokens, `.env` files, or personal home paths.
- **No Cloud Credentials Stored:** SaveVault delegates authentication and transport exclusively to your local `rclone` configuration.

---

## Documentation & License

- [Architecture Guide](docs/ARCHITECTURE.md)
- [Fedora 44 Setup & Packaging](docs/FEDORA_SETUP.md)
- Licensed under the [MIT License](LICENSE).
