# Arquitetura do SaveVault

## Visão Geral
O **SaveVault** é um gerenciador desktop nativo e *local-first* para Linux focado em sincronização e backup automático em nuvem de diretórios locais (projetos, documentos, configurações, arquivos criativos ou perfis de jogos). Construído com **Tauri v2** (Rust/Tokio no core, **Next.js App Router** com Static Export + TypeScript + Tailwind CSS v4 via `@tailwindcss/postcss` no frontend), segue **Clean Architecture** e princípios **SOLID**.

## Camada de Frontend (`src/`)
- **Next.js App Router (`output: 'export'`):** Gera artefatos estáticos puros na pasta `out/` consumidos pelo `frontendDist` do Tauri v2 sem exigir servidor Node.js em produção.
- **Fronteira Client-Side (`"use client"`):** `src/app/layout.tsx` mantém o tema escuro e os metadados, enquanto `src/app/page.tsx`, `src/hooks/useSaveVault.ts` e `src/services/api.ts` se comunicam com o backend via IPC tipado (`invoke` e eventos `listen`).
- **Estilização:** Tailwind CSS v4 exclusivo via tokens `@theme` em `src/app/globals.css`, sem CSS customizado nem estilos inline.

## Camadas do Backend (`src-tauri/src/`)
1. **Domain (`domain/models.rs`)**
   - Estruturas imutáveis serializadas em `camelCase`: `GameEntry` (perfil monitorado), `SyncStatus`, `SyncProgressPayload`, `AppConfig`, `OperationLogEntry`, `LudusaviDiscoveredGame`, `SteamCoverMatch` e o envelope padronizado `ApiResponse<T>`.
   - Cada perfil armazena múltiplos caminhos locais em `savePaths: Vec<String>` e um identificador remoto sanitizado e estável (`remoteFolderName`).
2. **Infrastructure (`infrastructure/`)**
   - `storage.rs`: Leitura/escrita atômica em `~/.config/savevault/config.json` (arquivo temporário + `fs::rename`).
   - `rclone.rs`: Integração assíncrona via `tokio::process::Command` com `rclone`, incluindo streaming em tempo real via `--stats 400ms --use-json-log` e drenagem concorrente de `stdout`/`stderr` com `tokio::join!`.
   - `watcher.rs`: Monitoramento recursivo em segundo plano com a crate `notify` sobre todos os caminhos de `savePaths`, aplicando debounce cancelável de **5 segundos** por perfil em `tokio::select!`.
   - `ludusavi.rs` e `steam.rs`: Integrações opcionais de conveniência para importar diretórios de saves via `ludusavi backup --preview --api` e buscar capas visuais via `storesearch` sem bloqueio de CORS.
3. **Application (`application/`)**
   - `state.rs`: Estado global sincronizado (`tokio::sync::RwLock`) com controle de concorrência (`in_flight_games`), supressão de eventos durante restauração (`suppressed_games`) e histórico circular de logs.
   - `service.rs`: Orquestração compartilhada entre UI, watcher e system tray, emitindo `savevault://state-changed`, `savevault://sync-progress` e `savevault://sync-progress-end`.
   - `commands.rs`: Comandos `#[tauri::command]` retornando sempre `ApiResponse<T>`.
   - `tray.rs`: Bandeja do sistema (GNOME AppIndicator) com sincronização dinâmica do estado de auto-sync e interceptação de fechamento da janela (`hide()` em vez de encerrar).

## Mapeamento Remoto Multi-Caminho (`rclone`)
Cada caminho em `savePaths` é mapeado para um slot isolado no remoto configurado:
- Destino principal: `<remote_base_path>/<remoteFolderName>/path_<indice>`
- Histórico seguro (`--backup-dir`): `<remote_base_path>/_historico/<remoteFolderName>/<YYYY-MM-DD_HH-MM>/path_<indice>`

Essa estrutura evita colisões quando um perfil monitora múltiplas pastas com nomes finais idênticos e garante que adicionar novos caminhos não invalide backups anteriores.

## Classificação de Integridade (5 Estados)
Para cada caminho em `savePaths`, sem baixar arquivos:
1. Valida existência da pasta local — se ausente, resulta em `ERROR`.
2. Consulta `rclone lsjson --recursive --files-only` no slot remoto — se inexistente ou vazio, resulta em `UNTRACKED`.
3. Executa `rclone check` — se exit code `0`, o slot está `SYNCED`.
4. Em caso de divergência, compara o maior `ModTime` local vs remoto via `lsjson` — se o remoto for mais recente, `CLOUD_NEWER`; caso contrário, `PENDING`.
5. Agregação por perfil segue prioridade de severidade: `ERROR` > `CLOUD_NEWER` > `PENDING` > `UNTRACKED` > `SYNCED`.

## Restauração Segura e Prevenção de Loop
Antes de copiar da nuvem para o disco local:
1. O perfil é adicionado a `suppressed_games` para impedir que o `watcher` dispare um upload após a escrita local.
2. O conteúdo atual de cada caminho local é copiado para `~/.local/share/savevault/local-backups/<remoteFolderName>/<YYYY-MM-DD_HH-MM-SS>/path_<indice>`.
3. Executa `rclone copy` com streaming de progresso e remove o bloqueio após um curto *cooldown*.

## Segurança & Compatibilidade Linux / Wayland
- **`assetProtocol.scope` restrito:** O `tauri.conf.json` bloqueia explicitamente `$HOME/.ssh/**`, `$HOME/.gnupg/**` e `$HOME/.config/**`, exigindo `requireLiteralLeadingDot: true`.
- **Mitigação Wayland / NVIDIA:** No início de `main.rs`, antes da inicialização do WebKitGTK, o aplicativo define `WEBKIT_DISABLE_DMABUF_RENDERER=1` caso ainda não esteja presente no ambiente.
