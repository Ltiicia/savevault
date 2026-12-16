export type SyncStatus =
  | "SYNCED"
  | "PENDING"
  | "CLOUD_NEWER"
  | "UNTRACKED"
  | "ERROR";

export interface GameEntry {
  readonly id: string;
  readonly name: string;
  readonly remoteFolderName: string;
  readonly savePaths: readonly string[];
  readonly coverUrl: string | null;
  readonly autoSync: boolean;
  readonly status: SyncStatus;
  readonly lastSyncedAt: string | null;
  readonly lastCheckedAt: string | null;
  readonly lastError: string | null;
}

export interface AppConfig {
  readonly autoSyncEnabled: boolean;
  readonly remoteBasePath: string;
  readonly games: readonly GameEntry[];
}

export interface GameInput {
  readonly name: string;
  readonly savePaths: readonly string[];
  readonly coverUrl: string | null;
  readonly autoSync: boolean;
}

export interface OperationLogEntry {
  readonly id: string;
  readonly timestamp: string;
  readonly gameId: string | null;
  readonly gameName: string | null;
  readonly action: string;
  readonly command: string;
  readonly success: boolean;
  readonly output: string;
}

export interface RcloneHealthStatus {
  readonly installed: boolean;
  readonly remoteConfigured: boolean;
  readonly remoteReachable: boolean;
  readonly remoteName: string;
  readonly version: string | null;
  readonly message: string;
}

export interface LudusaviDiscoveredGame {
  readonly name: string;
  readonly savePaths: readonly string[];
  readonly alreadyTracked: boolean;
}

export interface LudusaviScanResult {
  readonly available: boolean;
  readonly games: readonly LudusaviDiscoveredGame[];
  readonly rawMessage: string;
}

export interface SteamCoverMatch {
  readonly appId: number;
  readonly name: string;
  readonly coverUrl: string;
}

export interface ApiResponse<TData> {
  readonly success: boolean;
  readonly data: TData | null;
  readonly error: string | null;
}

export interface FeedbackMessage {
  readonly kind: "success" | "error" | "info";
  readonly text: string;
}

export type SyncProgressOperation = "SYNC" | "RESTORE";

export interface SyncProgressPayload {
  readonly gameId: string;
  readonly gameName: string;
  readonly operation: SyncProgressOperation;
  readonly percentage: number;
  readonly transferredBytes: number;
  readonly totalBytes: number;
  readonly speedText: string;
  readonly etaText: string;
  readonly currentFile: string | null;
  readonly batchCurrent: number | null;
  readonly batchTotal: number | null;
}
