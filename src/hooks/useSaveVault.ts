"use client";

import { useCallback, useEffect, useState } from "react";
import type {
  AppConfig,
  FeedbackMessage,
  GameEntry,
  GameInput,
  LudusaviDiscoveredGame,
  LudusaviScanResult,
  OperationLogEntry,
  RcloneHealthStatus,
  SyncProgressPayload,
} from "@/domain/types";
import {
  saveVaultApi,
  subscribeToStateChanges,
  subscribeToSyncProgress,
  subscribeToSyncProgressEnd,
} from "@/services/api";

const INITIAL_CONFIG: AppConfig = {
  autoSyncEnabled: true,
  remoteBasePath: "gdrive:GameSaves",
  games: [],
};

function toErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}

export function useSaveVault() {
  const [config, setConfig] = useState<AppConfig>(INITIAL_CONFIG);
  const [rcloneHealth, setRcloneHealth] = useState<RcloneHealthStatus | null>(null);
  const [logs, setLogs] = useState<OperationLogEntry[]>([]);
  const [isLoadingInitial, setIsLoadingInitial] = useState(true);
  const [isCheckingAll, setIsCheckingAll] = useState(false);
  const [isSyncingAll, setIsSyncingAll] = useState(false);
  const [busyGameIds, setBusyGameIds] = useState<Record<string, boolean>>({});
  const [syncProgress, setSyncProgress] = useState<SyncProgressPayload | null>(null);
  const [feedback, setFeedback] = useState<FeedbackMessage | null>(null);

  const showFeedback = useCallback(
    (kind: FeedbackMessage["kind"], text: string) => {
      setFeedback({ kind, text });
    },
    [],
  );

  const clearFeedback = useCallback(() => {
    setFeedback(null);
  }, []);

  const refreshData = useCallback(async () => {
    const [latestConfig, latestLogs] = await Promise.all([
      saveVaultApi.getConfig(),
      saveVaultApi.getOperationLogs(),
    ]);
    setConfig(latestConfig);
    setLogs(latestLogs);
  }, []);

  const refreshRcloneHealth = useCallback(async () => {
    try {
      const health = await saveVaultApi.checkRcloneStatus();
      setRcloneHealth(health);
    } catch (error) {
      showFeedback("error", toErrorMessage(error));
    }
  }, [showFeedback]);

  useEffect(() => {
    let mounted = true;

    async function loadInitialState() {
      try {
        await Promise.all([refreshData(), refreshRcloneHealth()]);
      } catch (error) {
        if (mounted) {
          showFeedback("error", toErrorMessage(error));
        }
      } finally {
        if (mounted) {
          setIsLoadingInitial(false);
        }
      }
    }

    void loadInitialState();

    const unlistenStatePromise = subscribeToStateChanges(() => {
      void refreshData();
    });

    const unlistenProgressPromise = subscribeToSyncProgress((payload) => {
      if (mounted) {
        setSyncProgress(payload);
      }
    });

    const unlistenProgressEndPromise = subscribeToSyncProgressEnd(() => {
      if (mounted) {
        setSyncProgress(null);
      }
    });

    return () => {
      mounted = false;
      void unlistenStatePromise
        .then((unlisten) => unlisten())
        .catch(() => {});
      void unlistenProgressPromise
        .then((unlisten) => unlisten())
        .catch(() => {});
      void unlistenProgressEndPromise
        .then((unlisten) => unlisten())
        .catch(() => {});
    };
  }, [refreshData, refreshRcloneHealth, showFeedback]);

  const markGameBusy = useCallback((gameId: string, busy: boolean) => {
    setBusyGameIds((previous) => {
      if (busy) {
        return { ...previous, [gameId]: true };
      }
      const next = { ...previous };
      delete next[gameId];
      return next;
    });
  }, []);

  const toggleGlobalAutoSync = useCallback(
    async (enabled: boolean) => {
      try {
        await saveVaultApi.setGlobalAutoSync(enabled);
        await refreshData();
        showFeedback(
          "info",
          enabled
            ? "Sincronização automática global ativada."
            : "Sincronização automática global pausada.",
        );
      } catch (error) {
        showFeedback("error", toErrorMessage(error));
      }
    },
    [refreshData, showFeedback],
  );

  const toggleGameAutoSync = useCallback(
    async (gameId: string, autoSync: boolean) => {
      try {
        await saveVaultApi.toggleGameAutoSync(gameId, autoSync);
        await refreshData();
      } catch (error) {
        showFeedback("error", toErrorMessage(error));
      }
    },
    [refreshData, showFeedback],
  );

  const addGame = useCallback(
    async (input: GameInput): Promise<GameEntry> => {
      const created = await saveVaultApi.addGame(input);
      await refreshData();
      showFeedback("success", `${created.name} adicionado ao SaveVault.`);
      return created;
    },
    [refreshData, showFeedback],
  );

  const updateGame = useCallback(
    async (gameId: string, input: GameInput): Promise<GameEntry> => {
      const updated = await saveVaultApi.updateGame(gameId, input);
      await refreshData();
      showFeedback("success", `${updated.name} atualizado.`);
      return updated;
    },
    [refreshData, showFeedback],
  );

  const removeGame = useCallback(
    async (game: GameEntry) => {
      try {
        await saveVaultApi.removeGame(game.id);
        await refreshData();
        showFeedback("info", `${game.name} removido da lista local.`);
      } catch (error) {
        showFeedback("error", toErrorMessage(error));
      }
    },
    [refreshData, showFeedback],
  );

  const checkGameStatus = useCallback(
    async (game: GameEntry) => {
      markGameBusy(game.id, true);
      try {
        await saveVaultApi.checkGameStatus(game.id);
        await refreshData();
      } catch (error) {
        showFeedback("error", toErrorMessage(error));
      } finally {
        markGameBusy(game.id, false);
      }
    },
    [markGameBusy, refreshData, showFeedback],
  );

  const checkAllGames = useCallback(async () => {
    setIsCheckingAll(true);
    try {
      await Promise.all([saveVaultApi.checkAllGames(), refreshRcloneHealth()]);
      await refreshData();
      showFeedback("info", "Verificação de integridade concluída.");
    } catch (error) {
      showFeedback("error", toErrorMessage(error));
    } finally {
      setIsCheckingAll(false);
    }
  }, [refreshData, refreshRcloneHealth, showFeedback]);

  const syncGame = useCallback(
    async (game: GameEntry) => {
      markGameBusy(game.id, true);
      try {
        await saveVaultApi.syncGame(game.id);
        await refreshData();
        showFeedback("success", `Arquivos de ${game.name} sincronizados com a nuvem.`);
      } catch (error) {
        await refreshData();
        showFeedback("error", toErrorMessage(error));
      } finally {
        markGameBusy(game.id, false);
      }
    },
    [markGameBusy, refreshData, showFeedback],
  );

  const syncAllGames = useCallback(async () => {
    setIsSyncingAll(true);
    try {
      await saveVaultApi.syncAllGames();
      await refreshData();
      showFeedback("success", "Sincronização em lote concluída.");
    } catch (error) {
      await refreshData();
      showFeedback("error", toErrorMessage(error));
    } finally {
      setIsSyncingAll(false);
    }
  }, [refreshData, showFeedback]);

  const restoreGame = useCallback(
    async (game: GameEntry) => {
      markGameBusy(game.id, true);
      try {
        await saveVaultApi.restoreGame(game.id);
        await refreshData();
        showFeedback(
          "success",
          `Arquivos de ${game.name} restaurados com backup local de segurança.`,
        );
      } catch (error) {
        await refreshData();
        showFeedback("error", toErrorMessage(error));
      } finally {
        markGameBusy(game.id, false);
      }
    },
    [markGameBusy, refreshData, showFeedback],
  );

  const openLocalFolder = useCallback(
    async (path: string) => {
      try {
        await saveVaultApi.openLocalFolder(path);
      } catch (error) {
        showFeedback("error", toErrorMessage(error));
      }
    },
    [showFeedback],
  );

  const scanLudusavi = useCallback(async (): Promise<LudusaviScanResult> => {
    return saveVaultApi.scanLudusavi();
  }, []);

  const importLudusaviGames = useCallback(
    async (selectedGames: readonly LudusaviDiscoveredGame[]) => {
      const imported = await saveVaultApi.importLudusaviGames(selectedGames);
      await refreshData();
      showFeedback(
        "success",
        `${imported.length} perfil(is) importado(s) via Ludusavi.`,
      );
    },
    [refreshData, showFeedback],
  );

  const clearLogs = useCallback(async () => {
    try {
      await saveVaultApi.clearOperationLogs();
      await refreshData();
    } catch (error) {
      showFeedback("error", toErrorMessage(error));
    }
  }, [refreshData, showFeedback]);

  return {
    config,
    rcloneHealth,
    logs,
    isLoadingInitial,
    isCheckingAll,
    isSyncingAll,
    busyGameIds,
    syncProgress,
    feedback,
    clearFeedback,
    toggleGlobalAutoSync,
    toggleGameAutoSync,
    addGame,
    updateGame,
    removeGame,
    checkGameStatus,
    checkAllGames,
    syncGame,
    syncAllGames,
    restoreGame,
    openLocalFolder,
    scanLudusavi,
    importLudusaviGames,
    clearLogs,
    refreshRcloneHealth,
  };
}
