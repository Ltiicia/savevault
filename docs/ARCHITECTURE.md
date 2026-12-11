# Arquitetura do SaveVault

## Visão Geral
O **SaveVault** é um aplicativo desktop nativo para Linux construído com **Tauri v2** (Rust no core, **Next.js App Router** com Static Export + TypeScript + Tailwind CSS v4 via `@tailwindcss/postcss` no frontend), seguindo **Clean Architecture** e princípios **SOLID**.

## Camada de Frontend (`src/`)
- **Next.js App Router (`output: 'export'`):** Gera artefatos estáticos puros na pasta `out/` consumidos pelo `frontendDist` do Tauri v2 sem exigir servidor Node.js em produção.
- **Fronteira Client-Side (`"use client"`):** `src/app/layout.tsx` mantém o tema escuro e os metadados no shell da página, enquanto `src/app/page.tsx` e os hooks/serviços executam no cliente para comunicação IPC via `@tauri-apps/api/core` (`invoke`).
- **Estilização:** Tailwind CSS v4 exclusivo via tokens `@theme` em `src/app/globals.css`.

## Camadas do Backend (`src-tauri/src/`)
1. **Domain (`domain/models.rs`)**
   - Estruturas imutáveis e puras serializadas em `camelCase`: `GameEntry`, `SyncStatus`, `AppConfig`, `OperationLogEntry`, `LudusaviDiscoveredGame`, `SteamCoverMatch` e o envelope padronizado `ApiResponse<T>`.
   - Cada `GameEntry` armazena múltiplos caminhos locais em `savePaths: Vec<String>` e um identificador remoto sanitizado e estável (`remoteFolderName`).
2. **Infrastructure (`infrastructure/`)**
   - `storage.rs`: Leitura/escrita atômica em `~/.config/savevault/config.json` (arquivo temporário + `fs::rename`).
   - `rclone.rs`: Integração assíncrona via `tokio::process::Command` com `rclone`.
   - `ludusavi.rs`: Detecção de jogos instalados via `ludusavi backup --preview --api`.
   - `steam.rs`: Consulta à API pública `storesearch` da Steam para preencher automaticamente capas verticais (`library_600x900.jpg`) sem problemas de CORS no WebView.
   - `watcher.rs`: Monitoramento em segundo plano com a crate `notify` sobre todos os caminhos de `savePaths`, aplicando debounce cancelável de **5 segundos** por jogo.
3. **Application (`application/`)**
   - `state.rs`: Estado global sincronizado (`tokio::sync::RwLock`) com controle de concorrência por jogo (`inFlightGames`), supressão de eventos durante restauração (`suppressedGames`) e histórico circular de logs.
   - `commands.rs`: Comandos `#[tauri::command]` retornando sempre `ApiResponse<T>`.
   - `tray.rs`: Bandeja do sistema (GNOME AppIndicator) com sincronização dinâmica do estado de auto-sync e interceptação de fechamento da janela (`hide()` em vez de encerrar).

## Mapeamento Remoto Multi-Caminho (`rclone`)
Cada caminho em `savePaths` é mapeado para um slot isolado no remoto:
- Destino principal: `gdrive:GameSaves/<remoteFolderName>/path_<indice>`
- Histórico seguro (`--backup-dir`): `gdrive:GameSaves/_historico/<remoteFolderName>/<YYYY-MM-DD_HH-MM>/path_<indice>`

Essa estrutura evita colisões quando um mesmo jogo possui múltiplas pastas de save com nomes idênticos (ex.: dados em `compatdata` + configurações em `~/.config`) e garante que adicionar novos caminhos não invalide backups anteriores.

## Classificação de Integridade (5 Estados)
Para cada caminho em `savePaths`, sem baixar arquivos:
1. Valida existência da pasta local — se ausente, resulta em `ERROR`.
2. Consulta `rclone lsjson --recursive` no slot remoto — se inexistente ou vazio, resulta em `UNTRACKED`.
3. Executa `rclone check` — se exit code `0`, o slot está `SYNCED`.
4. Em caso de divergência, compara o maior `ModTime` local vs remoto via `lsjson` — se o remoto for mais recente, `CLOUD_NEWER`; caso contrário, `PENDING`.
5. Agregação por jogo segue prioridade de severidade: `ERROR` > `CLOUD_NEWER` > `PENDING` > `UNTRACKED` > `SYNCED`.

## Restauração Segura e Prevenção de Loop
Antes de copiar do Google Drive para o disco local:
1. O jogo é adicionado a `suppressedGames` para impedir que o `watcher` dispare um upload após a escrita local.
2. O conteúdo atual de cada caminho local é copiado para `~/.local/share/savevault/local-backups/<remoteFolderName>/<YYYY-MM-DD_HH-MM-SS>/path_<indice>`.
3. Executa `rclone copy` do remoto para o local e remove o bloqueio após um curto *cooldown*.

## Compatibilidade Linux / Wayland / NVIDIA
No início de `main.rs`, antes da inicialização do runtime WebKitGTK, o aplicativo define `WEBKIT_DISABLE_DMABUF_RENDERER=1` caso a variável ainda não esteja presente no ambiente.
