# SaveVault

🌐 [English](./README.md) · **Português (BR)**

**Gerenciador desktop nativo e *local-first* para sincronização de pastas e backup automático em nuvem no Linux e Windows, construído com Tauri v2, Rust e Next.js.**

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

![Prévia do Dashboard do SaveVault](docs/assets/dashboard-preview.png)

---

## Visão Geral

O **SaveVault** é um aplicativo desktop leve e multiplataforma para **Linux** (AppImage, `.deb`, `.rpm`) e **Windows** (`.exe` NSIS), projetado para monitorar diretórios locais e automatizar backups versionados na nuvem via `rclone` — sem a sobrecarga do Electron nem dependência de um provedor único. Cada perfil monitorado pode acompanhar múltiplos caminhos locais simultaneamente, verificar integridade na nuvem sem baixar arquivos, transmitir progresso em tempo real e restaurar snapshots com segurança.

## Casos de Uso Principais

- **Projetos Ativos de Engenharia & Pesquisa:** Backup contínuo em segundo plano de experimentos locais, datasets ou artefatos de trabalho ainda não enviados ao Git.
- **Dotfiles & Configurações Locais:** Snapshots versionados de configurações de editor, perfis de shell e preferências de ferramentas em estações Linux e Windows.
- **Assets Criativos & Mídia:** Sincronização não destrutiva na nuvem com histórico por data/hora (`--backup-dir`) antes de sobrescrever arquivos remotos.
- **Saves & Perfis de Jogos:** Descoberta opcional com um clique via `ludusavi` e busca opcional de capas para diretórios de saves locais.

---

## Destaques de Engenharia & Arquitetura

- **Arquitetura Nativa Híbrida:** Core assíncrono em Rust (`tokio`) combinado com Next.js App Router em exportação estática (`output: "export"`), comunicando-se via comandos Tauri IPC estritamente tipados sob o envelope uniforme `ApiResponse<T>`.
- **Observador de Arquivos com Debounce (5s):** Monitoramento recursivo de diretórios via `notify` orquestrado em `tokio::select!` com temporizadores canceláveis de 5 segundos por perfil, consolidando rajadas de escrita em disco antes de iniciar o upload e recarregando dinamicamente ao editar perfis.
- **Streaming de Progresso em Tempo Real:** Drenagem concorrente de `stdout`/`stderr` (`tokio::join!`) no comando `rclone copy --stats 400ms --use-json-log`, parseando eventos JSON e emitindo `savevault://sync-progress` (porcentagem, velocidade de transferência, ETA, arquivo atual e progresso em lote) tanto para a barra global quanto para os cards individuais.
- **Classificação de Integridade em 5 Estados:** Combina `rclone lsjson --recursive --files-only`, `rclone check` e comparação do `ModTime` mais recente — sem baixar arquivos remotos — para classificar cada perfil multi-caminho como `SYNCED`, `PENDING`, `CLOUD_NEWER`, `UNTRACKED` ou `ERROR`.
- **Controle de Concorrência, Persistência Atômica & Rollbacks Seguros:**
  - Trava `in_flight_games` impede execuções sobrepostas de sync, check ou restauração no mesmo perfil.
  - Trava de *cooldown* `suppressed_games` evita que o observador de arquivos dispare um novo upload logo após restaurar arquivos da nuvem.
  - Escrita atômica (`config.json.tmp` + `fs::rename`) protege o arquivo local de configuração JSON no XDG/AppData.
  - Snapshots locais recursivos antes da restauração e histórico remoto versionado via `--backup-dir` previnem perda acidental de dados.
- **Integração Nativa & Empacotamento Multiplataforma:**
  - Abertura nativa de pastas via `tauri-plugin-opener` (`opener:allow-open-path`) em gerenciadores de arquivos Linux e no Windows Explorer.
  - Bandeja do sistema (*System Tray*) com monitoramento em segundo plano (`Abrir Painel`, `Sincronizar Tudo Agora`, `Pausar/Retomar Sync Automático` dinâmico e `Sair`) além de notificações nativas.
  - Isolamento de processos em segundo plano no Windows (`CREATE_NO_WINDOW`) evitando janelas de console piscando durante chamadas ao `rclone`/`ludusavi`.
  - Mitigação no Linux Wayland + NVIDIA para WebKitGTK (`WEBKIT_DISABLE_DMABUF_RENDERER=1` isolado com `#[cfg(target_os = "linux")]`).
  - Pipeline automatizada de releases no GitHub Actions (`.github/workflows/release.yml`) gerando instaladores `.AppImage`, `.deb`, `.rpm` e `.exe` NSIS.

---

## Estrutura do Projeto

```text
SavesManager/
├── .github/
│   └── workflows/
│       └── release.yml            # Pipeline de releases multi-SO (Linux + Windows)
├── .githooks/
│   └── pre-commit                 # Proteção contra commit de segredos e caminhos locais
├── docs/
│   ├── assets/                    # Screenshots da interface e ativos visuais
│   ├── ARCHITECTURE.md            # Arquitetura em camadas e máquina de estados do sync
│   └── SETUP.md                   # Guia de dependências e build (Linux e Windows)
├── src/
│   ├── app/                       # Shell Next.js App Router (globals.css, layout, page)
│   ├── components/                # Componentes UI stateless, modais, logs e cards
│   ├── domain/                    # Contratos TypeScript estritos (zero `any`)
│   ├── hooks/                     # Estado reativo e listeners Tauri (useSaveVault)
│   ├── lib/                       # Formatação de caminhos multiplataforma e utilitários
│   └── services/                  # Ponte tipada para IPC Tauri, diálogos e asset protocol
└── src-tauri/
    ├── capabilities/              # Permissões desktop com menor privilégio (Tauri v2)
    ├── icons/                     # Ícones da aplicação (.png para Linux, .ico para Windows)
    ├── src/
    │   ├── application/           # AppState, orquestração, bandeja e comandos IPC
    │   ├── domain/                # Modelos imutáveis Rust e envelope ApiResponse<T>
    │   ├── infrastructure/        # Storage JSON atômico, streaming rclone e watcher notify
    │   ├── lib.rs                 # Builder Tauri, plugins e ciclo de vida da janela
    │   └── main.rs                # Ponto de entrada com mitigação DMA-BUF no Linux
    ├── Cargo.toml
    └── tauri.conf.json            # Static export, assetProtocol restrito e empacotamento
```

---

## Instalação e Pré-requisitos

### Download Rápido (Instaladores Pré-compilados)

Baixe o instalador nativo mais recente diretamente em [**GitHub Releases**](https://github.com/Ltiicia/savevault/releases/latest):

| Sistema / Distribuição | Arquivo de Instalação | Como Instalar / Executar |
|---|---|---|
| **Windows (10 / 11)** | `SaveVault_*_x64-setup.exe` | Execute o instalador NSIS |
| **Fedora / RHEL / openSUSE** | `SaveVault-*.rpm` | `sudo dnf install ./SaveVault-*.rpm` |
| **Ubuntu / Debian** | `SaveVault_*.deb` | `sudo apt install ./SaveVault_*.deb` |
| **Qualquer outra distro Linux** | `SaveVault_*.AppImage` | `chmod +x SaveVault_*.AppImage && ./SaveVault_*.AppImage` |

### Instalar o `rclone` e Configurar um Remoto

O SaveVault utiliza a configuração local do `rclone` para autenticar e transferir arquivos:

- **Fedora:** `sudo dnf install -y rclone`
- **Ubuntu / Debian:** `sudo apt-get install -y rclone`
- **Arch Linux:** `sudo pacman -S rclone`
- **Windows:** `winget install Rclone.Rclone`

Configure seu remoto na nuvem (por exemplo, `gdrive`) e crie a pasta de destino:

```bash
rclone config
rclone mkdir gdrive:GameSaves
```

### Compilar a Partir do Código-Fonte (Para Desenvolvedores)

Consulte [docs/SETUP.md](docs/SETUP.md) para as dependências completas de cada sistema operacional (WebKitGTK, Visual Studio C++ Build Tools, GNOME AppIndicator).

```bash
git clone git@github.com:Ltiicia/savevault.git
cd savevault
git config core.hooksPath .githooks

npm install
npm run typecheck
npm run build
npm run tauri dev
```

Gerar instaladores nativos localmente no Linux:

```bash
npm run tauri build -- --bundles appimage,deb,rpm
```

Ou no Windows:

```powershell
npm run tauri build -- --bundles nsis
```

### Releases Automatizadas (GitHub Actions)

Ao enviar uma tag de versão (ex.: `git tag v0.1.0 && git push origin v0.1.0`) ou acionar manualmente o workflow `Release SaveVault`, o GitHub Actions compila os pacotes `.AppImage`, `.deb`, `.rpm` e `.exe` NSIS e os publica como rascunho na aba *Releases*.

---

## Segurança

- **Escopo Restrito de Assets:** O `tauri.conf.json` impõe regras explícitas de bloqueio (`deny`) em `assetProtocol.scope` para `$HOME/.ssh/**`, `$HOME/.gnupg/**` e `$HOME/.config/**`, com `requireLiteralLeadingDot: true`.
- **Bloqueio de Segredos no Pre-Commit:** `.githooks/pre-commit` impede commits acidentais de configurações de sincronização remota, chaves privadas, tokens de acesso, arquivos `.env` ou caminhos pessoais.
- **Sem Credenciais Armazenadas:** O SaveVault delega toda a autenticação e transporte exclusivamente à configuração local do seu `rclone`.

---

## Documentação e Licença

- [Guia de Arquitetura](docs/ARCHITECTURE.md)
- [Guia de Setup (Linux & Windows)](docs/SETUP.md)
- Distribuído sob a [Licença MIT](LICENSE).
