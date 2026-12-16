"use client";

import {
  Cloud,
  CloudOff,
  Loader2,
  Plus,
  RefreshCw,
  ScanSearch,
  ShieldCheck,
  Terminal,
  Upload,
} from "lucide-react";
import type { RcloneHealthStatus } from "@/domain/types";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";

interface HeaderBarProps {
  readonly rcloneHealth: RcloneHealthStatus | null;
  readonly autoSyncEnabled: boolean;
  readonly remoteBasePath: string;
  readonly totalGames: number;
  readonly logCount: number;
  readonly isCheckingAll: boolean;
  readonly isSyncingAll: boolean;
  readonly onToggleGlobalAutoSync: (enabled: boolean) => void;
  readonly onAddGameClick: () => void;
  readonly onImportLudusaviClick: () => void;
  readonly onCheckAllClick: () => void;
  readonly onSyncAllClick: () => void;
  readonly onOpenLogsClick: () => void;
}

export function HeaderBar({
  rcloneHealth,
  autoSyncEnabled,
  remoteBasePath,
  totalGames,
  logCount,
  isCheckingAll,
  isSyncingAll,
  onToggleGlobalAutoSync,
  onAddGameClick,
  onImportLudusaviClick,
  onCheckAllClick,
  onSyncAllClick,
  onOpenLogsClick,
}: HeaderBarProps) {
  const isConnected = Boolean(rcloneHealth?.remoteReachable);
  const connectionText = rcloneHealth
    ? isConnected
      ? `Conectado a ${rcloneHealth.remoteName}`
      : rcloneHealth.message
    : "Verificando rclone…";

  return (
    <header className="sticky top-0 z-30 border-b border-vault-border bg-vault-canvas/95 backdrop-blur-md">
      <div className="mx-auto flex w-full max-w-7xl flex-col gap-4 px-6 py-4 lg:flex-row lg:items-center lg:justify-between">
        <div className="flex flex-wrap items-center gap-4">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg border border-vault-border bg-vault-card text-status-synced">
              <ShieldCheck className="h-5 w-5" aria-hidden="true" />
            </div>
            <div>
              <div className="flex items-center gap-2">
                <h1 className="text-base font-semibold tracking-tight text-vault-ink">
                  SaveVault
                </h1>
                <span className="rounded-md border border-vault-border bg-vault-surface px-1.5 py-0.5 font-mono text-[11px] tabular-nums text-vault-muted">
                  {totalGames} {totalGames === 1 ? "pasta" : "pastas"}
                </span>
              </div>
              <p
                className="font-mono text-xs text-vault-subtle"
                translate="no"
              >
                {remoteBasePath}
              </p>
            </div>
          </div>

          <div
            className="flex items-center gap-2 rounded-full border border-vault-border bg-vault-surface px-3 py-1 text-xs"
            title={rcloneHealth?.version ?? connectionText}
          >
            {isConnected ? (
              <Cloud className="h-3.5 w-3.5 shrink-0 text-status-synced" aria-hidden="true" />
            ) : (
              <CloudOff className="h-3.5 w-3.5 shrink-0 text-status-error" aria-hidden="true" />
            )}
            <span className={isConnected ? "text-vault-body" : "text-status-error"}>
              {connectionText}
            </span>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-2.5">
          <div className="flex items-center gap-2.5 rounded-md border border-vault-border bg-vault-surface px-3 py-1.5">
            <label
              htmlFor="global-auto-sync-switch"
              className="cursor-pointer text-xs font-medium text-vault-body"
            >
              {autoSyncEnabled ? "Sync Automático Ativo" : "Sync Automático Pausado"}
            </label>
            <Switch
              id="global-auto-sync-switch"
              checked={autoSyncEnabled}
              onCheckedChange={onToggleGlobalAutoSync}
              aria-label="Alternar sincronização automática global"
            />
          </div>

          <Button
            variant="default"
            size="sm"
            onClick={onAddGameClick}
          >
            <Plus className="h-3.5 w-3.5" aria-hidden="true" />
            Adicionar Pasta
          </Button>

          <Button
            variant="secondary"
            size="sm"
            onClick={onImportLudusaviClick}
          >
            <ScanSearch className="h-3.5 w-3.5" aria-hidden="true" />
            Importar via Ludusavi
          </Button>

          <Button
            variant="secondary"
            size="sm"
            onClick={onCheckAllClick}
            disabled={isCheckingAll || totalGames === 0}
          >
            {isCheckingAll ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
            ) : (
              <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            {isCheckingAll ? "Verificando…" : "Verificar Todos Agora"}
          </Button>

          <Button
            variant="secondary"
            size="sm"
            onClick={onSyncAllClick}
            disabled={isSyncingAll || totalGames === 0}
          >
            {isSyncingAll ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
            ) : (
              <Upload className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            {isSyncingAll ? "Sincronizando…" : "Sincronizar Tudo"}
          </Button>

          <Button
            variant="ghost"
            size="sm"
            onClick={onOpenLogsClick}
            aria-label="Abrir histórico de logs"
          >
            <Terminal className="h-3.5 w-3.5" aria-hidden="true" />
            <span>Logs</span>
            <span className="rounded bg-vault-elevated px-1.5 py-0.5 font-mono text-[11px] tabular-nums text-vault-muted">
              {logCount}
            </span>
          </Button>
        </div>
      </div>
    </header>
  );
}
