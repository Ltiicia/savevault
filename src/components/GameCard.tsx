"use client";

import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  CloudDownload,
  FolderOpen,
  HardDrive,
  Loader2,
  Pencil,
  RefreshCw,
  Trash2,
  Upload,
} from "lucide-react";
import { useEffect, useState } from "react";
import type { GameEntry, SyncProgressPayload, SyncStatus } from "@/domain/types";
import { extractInitials, formatShortPath, formatTimestamp } from "@/lib/utils";
import { resolveCoverImageSource } from "@/services/api";
import { Badge, type BadgeProps } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { Switch } from "@/components/ui/switch";

interface GameCardProps {
  readonly game: GameEntry;
  readonly isBusy: boolean;
  readonly activeProgress: SyncProgressPayload | null;
  readonly onSyncClick: (game: GameEntry) => void;
  readonly onCheckClick: (game: GameEntry) => void;
  readonly onRestoreClick: (game: GameEntry) => void;
  readonly onOpenFolderClick: (path: string) => void;
  readonly onEditClick: (game: GameEntry) => void;
  readonly onRemoveClick: (game: GameEntry) => void;
  readonly onToggleAutoSync: (gameId: string, enabled: boolean) => void;
}

interface StatusPresentation {
  readonly label: string;
  readonly variant: NonNullable<BadgeProps["variant"]>;
  readonly icon: typeof CheckCircle2;
}

const STATUS_MAP: Record<SyncStatus, StatusPresentation> = {
  SYNCED: {
    label: "Sincronizado",
    variant: "synced",
    icon: CheckCircle2,
  },
  PENDING: {
    label: "Pendente",
    variant: "pending",
    icon: Clock,
  },
  CLOUD_NEWER: {
    label: "Nuvem mais nova",
    variant: "cloudNewer",
    icon: CloudDownload,
  },
  UNTRACKED: {
    label: "Não enviado",
    variant: "untracked",
    icon: HardDrive,
  },
  ERROR: {
    label: "Erro",
    variant: "error",
    icon: AlertTriangle,
  },
};

export function GameCard({
  game,
  isBusy,
  activeProgress,
  onSyncClick,
  onCheckClick,
  onRestoreClick,
  onOpenFolderClick,
  onEditClick,
  onRemoveClick,
  onToggleAutoSync,
}: GameCardProps) {
  const [imageFailed, setImageFailed] = useState(false);
  const resolvedCover = resolveCoverImageSource(game.coverUrl);

  useEffect(() => {
    setImageFailed(false);
  }, [game.coverUrl]);

  const statusMeta = STATUS_MAP[game.status];
  const StatusIcon = statusMeta.icon;
  const primaryPath = game.savePaths[0] ?? "";
  const extraPathCount = Math.max(0, game.savePaths.length - 1);

  return (
    <article className="group flex flex-col overflow-hidden rounded-xl border border-vault-border bg-vault-card transition-transform duration-200 hover:-translate-y-0.5 hover:border-vault-border-strong motion-reduce:transition-none motion-reduce:hover:translate-y-0">
      <div className="relative flex gap-4 p-4">
        <div className="relative h-28 w-20 shrink-0 overflow-hidden rounded-lg border border-vault-border bg-vault-elevated">
          {resolvedCover && !imageFailed ? (
            <img
              src={resolvedCover}
              alt={`Capa de ${game.name}`}
              width={80}
              height={112}
              loading="lazy"
              onError={() => setImageFailed(true)}
              className="h-full w-full object-cover transition-transform duration-300 group-hover:scale-[1.03] motion-reduce:transition-none motion-reduce:group-hover:scale-100"
            />
          ) : (
            <div className="flex h-full w-full flex-col items-center justify-center bg-gradient-to-b from-vault-elevated to-vault-surface text-vault-muted">
              <span className="text-lg font-semibold tracking-wider text-vault-body">
                {extractInitials(game.name)}
              </span>
              <span className="mt-1 text-[10px] tracking-widest text-vault-subtle uppercase">
                Vault
              </span>
            </div>
          )}
        </div>

        <div className="flex min-w-0 flex-1 flex-col justify-between gap-2">
          <div className="flex items-start justify-between gap-2">
            <h2
              className="truncate text-base font-semibold tracking-tight text-vault-ink"
              title={game.name}
            >
              {game.name}
            </h2>
            <Badge variant={statusMeta.variant} className="shrink-0">
              <StatusIcon className="h-3 w-3" aria-hidden="true" />
              {statusMeta.label}
            </Badge>
          </div>

          <div className="space-y-1">
            <div className="flex items-center gap-1.5">
              <p
                className="min-w-0 flex-1 truncate font-mono text-xs text-vault-muted"
                title={game.savePaths.join("\n")}
                translate="no"
              >
                {primaryPath ? formatShortPath(primaryPath) : "Sem caminho configurado"}
              </p>
              {extraPathCount > 0 && (
                <span className="shrink-0 rounded border border-vault-border bg-vault-surface px-1.5 py-0.5 font-mono text-[10px] tabular-nums text-vault-muted">
                  +{extraPathCount}
                </span>
              )}
            </div>

            <p className="text-xs tabular-nums text-vault-subtle">
              Último sync: {formatTimestamp(game.lastSyncedAt)}
            </p>
          </div>

          {game.lastError && game.status === "ERROR" && (
            <p
              className="line-clamp-1 text-xs text-status-error"
              title={game.lastError}
            >
              {game.lastError}
            </p>
          )}
        </div>
      </div>

      {activeProgress && (
        <div className="space-y-1.5 border-t border-vault-border/80 bg-vault-surface/40 px-4 py-2.5">
          <div className="flex items-center justify-between gap-2 text-xs">
            <span className="min-w-0 truncate font-medium text-vault-body">
              {activeProgress.operation === "RESTORE" ? "Restaurando" : "Sincronizando"}
              {activeProgress.currentFile ? ` • ${activeProgress.currentFile}` : "…"}
            </span>
            <span className="shrink-0 font-mono tabular-nums text-vault-ink">
              {activeProgress.percentage}% · {activeProgress.speedText}
            </span>
          </div>
          <Progress
            value={activeProgress.percentage}
            tone={activeProgress.operation === "RESTORE" ? "restore" : "sync"}
            label={`Progresso de ${game.name}`}
          />
        </div>
      )}

      <div className="mt-auto flex flex-wrap items-center justify-between gap-2 border-t border-vault-border bg-vault-surface/70 px-4 py-2.5">
        <div className="flex items-center gap-2">
          <Switch
            id={`auto-sync-${game.id}`}
            checked={game.autoSync}
            disabled={isBusy}
            onCheckedChange={(checked) => onToggleAutoSync(game.id, checked)}
            aria-label={`Alternar auto-sync para ${game.name}`}
          />
          <label
            htmlFor={`auto-sync-${game.id}`}
            className="cursor-pointer text-xs text-vault-muted"
          >
            Auto-sync
          </label>
        </div>

        <div className="flex items-center gap-1">
          <Button
            variant="default"
            size="sm"
            disabled={isBusy}
            onClick={() => onSyncClick(game)}
          >
            {isBusy ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
            ) : (
              <Upload className="h-3.5 w-3.5" aria-hidden="true" />
            )}
            Sincronizar
          </Button>

          <Button
            variant="ghost"
            size="icon"
            disabled={isBusy}
            onClick={() => onCheckClick(game)}
            aria-label={`Verificar integridade de ${game.name}`}
            title="Verificar status no Drive"
          >
            <RefreshCw className="h-3.5 w-3.5" aria-hidden="true" />
          </Button>

          <Button
            variant="ghost"
            size="icon"
            disabled={isBusy}
            onClick={() => onRestoreClick(game)}
            aria-label={`Restaurar arquivos da nuvem para ${game.name}`}
            title="Restaurar da nuvem"
          >
            <CloudDownload className="h-3.5 w-3.5" aria-hidden="true" />
          </Button>

          <Button
            variant="ghost"
            size="icon"
            disabled={!primaryPath}
            onClick={() => onOpenFolderClick(primaryPath)}
            aria-label={`Abrir pasta local de ${game.name}`}
            title="Abrir pasta local"
          >
            <FolderOpen className="h-3.5 w-3.5" aria-hidden="true" />
          </Button>

          <Button
            variant="ghost"
            size="icon"
            disabled={isBusy}
            onClick={() => onEditClick(game)}
            aria-label={`Editar ${game.name}`}
            title="Editar pasta"
          >
            <Pencil className="h-3.5 w-3.5" aria-hidden="true" />
          </Button>

          <Button
            variant="ghost"
            size="icon"
            disabled={isBusy}
            onClick={() => onRemoveClick(game)}
            aria-label={`Remover ${game.name}`}
            title="Remover pasta"
            className="hover:text-status-error"
          >
            <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
          </Button>
        </div>
      </div>
    </article>
  );
}
