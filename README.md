# SaveVault

🌐 **English** · [Português (BR)](./README.pt-BR.md)

**Local-first desktop folder sync & automated cloud backup manager for Linux and Windows built with Tauri v2, Rust, and Next.js.**

[![GitHub Release](https://img.shields.io/github/v/release/Ltiicia/savevault?style=flat-square&color=10b981)](https://github.com/Ltiicia/savevault/releases/latest)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![Next.js](https://img.shields.io/badge/Next.js-App%20Router-000000?style=flat-square&logo=nextdotjs&logoColor=white)](https://nextjs.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-Strict-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-v4-06B6D4?style=flat-square&logo=tailwindcss&logoColor=white)](https://tailwindcss.com/)
[![Linux](https://img.shields.io/badge/Linux-AppImage%20%7C%20.deb%20%7C%20.rpm-FCC624?style=flat-square&logo=linux&logoColor=black)](./docs/SETUP.md)
[![Windows](https://img.shields.io/badge/Windows-.exe%20NSIS-0078D6?style=flat-square&logo=windows&logoColor=white)](./docs/SETUP.md)
[![rclone](https://img.shields.io/badge/Sync-rclone-3B82F6?style=flat-square)](https://rclone.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-59D499?style=flat-square)](./LICENSE)

![SaveVault Dashboard Preview](docs/assets/dashboard-preview.png)

---

## Overview

**SaveVault** is a lightweight, cross-platform desktop application for **Linux** (AppImage, `.deb`, `.rpm`) and **Windows** (`.exe` NSIS) designed to monitor local directories and automate versioned cloud backups via `rclone`—without Electron overhead or vendor lock-in. Each monitored profile can track multiple local paths simultaneously, verify cloud integrity without downloading files, stream real-time transfer progress, and restore snapshots safely.

## Key Use Cases

- **Active Engineering & Research Projects:** Continuous background backup of unpushed local experiments, datasets, or workspace artifacts.
- **Dotfiles & Local Configuration:** Versioned snapshots of editor configs, shell profiles, and local tool settings across Linux and Windows workstations.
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
  - Atomic writes (`config.json.tmp` + `fs::rename`) protect the local XDG/AppData JSON configuration.
  - Pre-restore recursive local snapshots and remote `--backup-dir` timestamped history prevent accidental data loss.
- **Cross-Platform OS Integration & Packaging:**
  - Native folder opening via `tauri-plugin-opener` (`opener:allow-open-path`) across Linux file managers and Windows Explorer.
  - System Tray with background monitoring (`Abrir Painel`, `Sincronizar Tudo Agora`, dynamic `Pausar/Retomar Sync Automático`, `Sair`) and native desktop notifications.
  - Windows background process spawn isolation (`CREATE_NO_WINDOW`) preventing console window flashes during `rclone`/`ludusavi` execution.
  - Linux Wayland + NVIDIA WebKitGTK mitigation (`WEBKIT_DISABLE_DMABUF_RENDERER=1` gated by `#[cfg(target_os = "linux")]`).
  - Automated multi-OS GitHub Actions release pipeline (`.github/workflows/release.yml`) producing `.AppImage`, `.deb`, `.rpm`, and Windows `.exe` NSIS installers.

---

## Project Structure

```text
SavesManager/
├── .github/
│   └── workflows/
│       └── release.yml            # Multi-OS release pipeline (Linux + Windows)
├── .githooks/
│   └── pre-commit                 # Secret & hardcoded local path commit guard
├── docs/
│   ├── assets/                    # UI screenshots and visual documentation assets
│   ├── ARCHITECTURE.md            # Layered architecture & sync state machine details
│   └── SETUP.md                   # Linux (Fedora/Ubuntu/Arch) & Windows build guide
├── src/
│   ├── app/                       # Next.js App Router shell (globals.css, layout, page)
│   ├── components/                # Stateless UI components, dialogs, logs drawer & cards
│   ├── domain/                    # Strict TypeScript domain contracts (zero `any`)
│   ├── hooks/                     # Reactive state & Tauri event listeners (useSaveVault)
│   ├── lib/                       # Cross-platform path formatting & Tailwind utilities
│   └── services/                  # Typed Tauri IPC, file dialog & asset protocol bridge
└── src-tauri/
    ├── capabilities/              # Scoped Tauri v2 desktop permissions
    ├── icons/                     # App icons (.png for Linux, .ico for Windows NSIS)
    ├── src/
    │   ├── application/           # AppState, service orchestration, tray & IPC commands
    │   ├── domain/                # Immutable Rust models & ApiResponse<T> envelope
    │   ├── infrastructure/        # Atomic JSON storage, rclone streamer, notify watcher
    │   ├── lib.rs                 # Tauri builder, plugins & window lifecycle wiring
    │   └── main.rs                # Entry point with Linux-gated DMA-BUF mitigation
    ├── Cargo.toml
    └── tauri.conf.json            # Static export config, restricted assetProtocol & bundles
```

---

## Installation & Prerequisites

### Quick Download (Pre-built Installers)

Download the latest native installer directly from [**GitHub Releases**](https://github.com/Ltiicia/savevault/releases/latest):

| Platform / Distribution | Installer Asset | Install / Run |
|---|---|---|
| **Windows (10 / 11)** | `SaveVault_*_x64-setup.exe` | Run the NSIS setup installer |
| **Fedora / RHEL / openSUSE** | `SaveVault-*.rpm` | `sudo dnf install ./SaveVault-*.rpm` |
| **Ubuntu / Debian** | `SaveVault_*.deb` | `sudo apt install ./SaveVault_*.deb` |
| **Any Linux Distribution** | `SaveVault_*.AppImage` | `chmod +x SaveVault_*.AppImage && ./SaveVault_*.AppImage` |

### Install `rclone` and Configure a Remote

SaveVault uses your local `rclone` configuration to authenticate and transfer files:

- **Fedora:** `sudo dnf install -y rclone`
- **Ubuntu / Debian:** `sudo apt-get install -y rclone`
- **Arch Linux:** `sudo pacman -S rclone`
- **Windows:** `winget install Rclone.Rclone`

Configure your cloud remote (e.g., `gdrive`) and initialize the target folder:

```bash
rclone config
rclone mkdir gdrive:GameSaves
```

### Build from Source (For Developers)

See [docs/SETUP.md](docs/SETUP.md) for full OS system dependencies (WebKitGTK, Visual Studio C++ Build Tools, GNOME AppIndicator).

```bash
git clone git@github.com:Ltiicia/savevault.git
cd savevault
git config core.hooksPath .githooks

npm install
npm run typecheck
npm run build
npm run tauri dev
```

Build native installers locally:

```bash
npm run tauri build -- --bundles appimage,deb,rpm
```

Or on Windows:

```powershell
npm run tauri build -- --bundles nsis
```

### Automated Releases (GitHub Actions)

Pushing a version tag (e.g. `git tag v0.1.0 && git push origin v0.1.0`) or triggering the `Release SaveVault` workflow manually builds `.AppImage`, `.deb`, `.rpm`, and Windows `.exe` NSIS installers as a draft GitHub Release.

---

## Security

- **Restricted Asset Scope:** `tauri.conf.json` enforces explicit `assetProtocol.scope` deny rules on `$HOME/.ssh/**`, `$HOME/.gnupg/**`, and `$HOME/.config/**` with `requireLiteralLeadingDot: true`.
- **Pre-Commit Secret Guard:** `.githooks/pre-commit` blocks accidental commits of remote sync configs, private keys, OAuth tokens, `.env` files, or personal home paths.
- **No Cloud Credentials Stored:** SaveVault delegates authentication and transport exclusively to your local `rclone` configuration.

---

## Documentation & License

- [Architecture Guide](docs/ARCHITECTURE.md)
- [Linux & Windows Setup Guide](docs/SETUP.md)
- Licensed under the [MIT License](LICENSE).
