import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open as openFileDialog } from "@tauri-apps/plugin-dialog";
import type {
  ApiResponse,
  AppConfig,
  GameEntry,
  GameInput,
  LudusaviDiscoveredGame,
  LudusaviScanResult,
  OperationLogEntry,
  RcloneHealthStatus,
  SteamCoverMatch,
  SyncProgressPayload,
} from "@/domain/types";

const STATE_CHANGED_EVENT = "savevault://state-changed";
const SYNC_PROGRESS_EVENT = "savevault://sync-progress";
const SYNC_PROGRESS_END_EVENT = "savevault://sync-progress-end";

async function invokeApi<TData>(
  command: string,
  payload?: Record<string, unknown>,
): Promise<TData> {
  const response = await invoke<ApiResponse<TData>>(command, payload);
  if (!response.success || response.data === null) {
    throw new Error(response.error ?? `Command "${command}" failed`);
  }
  return response.data;
}

export function resolveCoverImageSource(coverUrl: string | null): string | null {
  if (!coverUrl) {
    return null;
  }
  const trimmed = coverUrl.trim();
  if (!trimmed) {
    return null;
  }
  if (
    trimmed.startsWith("https://") ||
    trimmed.startsWith("http://") ||
    trimmed.startsWith("data:")
  ) {
    return trimmed;
  }
  if (typeof window === "undefined") {
    return trimmed;
  }
  return convertFileSrc(trimmed);
}

export async function pickLocalDirectory(): Promise<string | null> {
  const selected = await openFileDialog({
    directory: true,
    multiple: false,
    title: "Selecionar pasta de saves",
  });
  if (typeof selected === "string" && selected.trim().length > 0) {
    return selected;
  }
  return null;
}

export async function pickLocalCoverFile(): Promise<string | null> {
  const selected = await openFileDialog({
    directory: false,
    multiple: false,
    title: "Selecionar imagem de capa",
    filters: [
      {
        name: "Imagens",
        extensions: ["png", "jpg", "jpeg", "webp"],
      },
    ],
  });
  if (typeof selected === "string" && selected.trim().length > 0) {
    return selected;
  }
  return null;
}

export function subscribeToStateChanges(
  onStateChanged: () => void,
): Promise<UnlistenFn> {
  return listen(STATE_CHANGED_EVENT, () => {
    onStateChanged();
  });
}

export function subscribeToSyncProgress(
  onProgress: (payload: SyncProgressPayload) => void,
): Promise<UnlistenFn> {
  return listen<SyncProgressPayload>(SYNC_PROGRESS_EVENT, (event) => {
    onProgress(event.payload);
  });
}

export function subscribeToSyncProgressEnd(
  onEnd: () => void,
): Promise<UnlistenFn> {
  return listen(SYNC_PROGRESS_END_EVENT, () => {
    onEnd();
  });
}

export const saveVaultApi = {
  getConfig: () => invokeApi<AppConfig>("get_app_config"),
  checkRcloneStatus: () => invokeApi<RcloneHealthStatus>("check_rclone_status"),
  setRemoteBasePath: (remoteBasePath: string) =>
    invokeApi<AppConfig>("set_remote_base_path", { remoteBasePath }),
  setGlobalAutoSync: (enabled: boolean) =>
    invokeApi<boolean>("set_global_auto_sync", { enabled }),
  addGame: (input: GameInput) =>
    invokeApi<GameEntry>("add_game", { input }),
  updateGame: (gameId: string, input: GameInput) =>
    invokeApi<GameEntry>("update_game", { gameId, input }),
  removeGame: (gameId: string) =>
    invokeApi<boolean>("remove_game", { gameId }),
  toggleGameAutoSync: (gameId: string, autoSync: boolean) =>
    invokeApi<GameEntry>("toggle_game_auto_sync", { gameId, autoSync }),
  checkGameStatus: (gameId: string) =>
    invokeApi<GameEntry>("check_game_status", { gameId }),
  checkAllGames: () => invokeApi<GameEntry[]>("check_all_games"),
  syncGame: (gameId: string) =>
    invokeApi<GameEntry>("sync_game", { gameId }),
  syncAllGames: () => invokeApi<GameEntry[]>("sync_all_games"),
  restoreGame: (gameId: string) =>
    invokeApi<GameEntry>("restore_game", { gameId }),
  openLocalFolder: (path: string) =>
    invokeApi<boolean>("open_local_folder", { path }),
  scanLudusavi: () => invokeApi<LudusaviScanResult>("scan_ludusavi"),
  importLudusaviGames: (games: readonly LudusaviDiscoveredGame[]) =>
    invokeApi<GameEntry[]>("import_ludusavi_games", { games }),
  searchSteamCover: (query: string) =>
    invokeApi<SteamCoverMatch[]>("search_steam_cover", { query }),
  getOperationLogs: () => invokeApi<OperationLogEntry[]>("get_operation_logs"),
  clearOperationLogs: () => invokeApi<boolean>("clear_operation_logs"),
};
