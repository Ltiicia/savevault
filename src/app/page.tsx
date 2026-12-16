"use client";

import { CloudDownload, Plus, ScanSearch, Search, ShieldCheck, Upload, X } from "lucide-react";
import { useMemo, useState } from "react";
import type { GameEntry, GameInput } from "@/domain/types";
import { useSaveVault } from "@/hooks/useSaveVault";
import { ConfirmActionDialog } from "@/components/ConfirmActionDialog";
import { GameCard } from "@/components/GameCard";
import { GameFormDialog } from "@/components/GameFormDialog";
import { HeaderBar } from "@/components/HeaderBar";
import { LogsDrawer } from "@/components/LogsDrawer";
import { LudusaviImportDialog } from "@/components/LudusaviImportDialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Progress } from "@/components/ui/progress";

type PendingConfirmation =
  | { readonly kind: "restore"; readonly game: GameEntry }
  | { readonly kind: "remove"; readonly game: GameEntry }
  | null;

export default function SaveVaultPage() {
  const {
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
  } = useSaveVault();

  const [searchQuery, setSearchQuery] = useState("");
  const [formOpen, setFormOpen] = useState(false);
  const [editingGame, setEditingGame] = useState<GameEntry | null>(null);
  const [ludusaviOpen, setLudusaviOpen] = useState(false);
  const [logsOpen, setLogsOpen] = useState(false);
  const [pendingConfirmation, setPendingConfirmation] =
    useState<PendingConfirmation>(null);

  const filteredGames = useMemo(() => {
    const normalized = searchQuery.trim().toLowerCase();
    if (!normalized) {
      return config.games;
    }
    return config.games.filter(
      (game) =>
        game.name.toLowerCase().includes(normalized) ||
        game.savePaths.some((pathText) =>
          pathText.toLowerCase().includes(normalized),
        ),
    );
  }, [config.games, searchQuery]);

  const handleOpenAddModal = () => {
    setEditingGame(null);
    setFormOpen(true);
  };

  const handleOpenEditModal = (game: GameEntry) => {
    setEditingGame(game);
    setFormOpen(true);
  };

  const handleSubmitGameForm = async (
    input: GameInput,
    editingGameId: string | null,
  ) => {
    if (editingGameId) {
      await updateGame(editingGameId, input);
      return;
    }
    await addGame(input);
  };

  const handleConfirmPending = () => {
    if (!pendingConfirmation) {
      return;
    }
    if (pendingConfirmation.kind === "restore") {
      void restoreGame(pendingConfirmation.game);
      return;
    }
    void removeGame(pendingConfirmation.game);
  };

  return (
    <div className="min-h-screen bg-vault-canvas text-vault-ink">
      <HeaderBar
        rcloneHealth={rcloneHealth}
        autoSyncEnabled={config.autoSyncEnabled}
        remoteBasePath={config.remoteBasePath}
        totalGames={config.games.length}
        logCount={logs.length}
        isCheckingAll={isCheckingAll}
        isSyncingAll={isSyncingAll}
        onToggleGlobalAutoSync={toggleGlobalAutoSync}
        onAddGameClick={handleOpenAddModal}
        onImportLudusaviClick={() => setLudusaviOpen(true)}
        onCheckAllClick={checkAllGames}
        onSyncAllClick={syncAllGames}
        onOpenLogsClick={() => setLogsOpen(true)}
      />

      {syncProgress && (
        <section
          aria-live="polite"
          aria-label="Progresso da operação em andamento"
          className="border-b border-vault-border bg-vault-surface/90 backdrop-blur-sm"
        >
          <div className="mx-auto flex w-full max-w-7xl flex-col gap-2 px-6 py-3">
            <div className="flex flex-wrap items-center justify-between gap-3 text-xs">
              <div className="flex min-w-0 items-center gap-2">
                {syncProgress.operation === "RESTORE" ? (
                  <CloudDownload className="h-3.5 w-3.5 shrink-0 text-status-cloud" aria-hidden="true" />
                ) : (
                  <Upload className="h-3.5 w-3.5 shrink-0 text-status-synced" aria-hidden="true" />
                )}
                <span className="font-medium text-vault-ink">
                  {syncProgress.operation === "RESTORE" ? "Restaurando" : "Sincronizando"}{" "}
                  {syncProgress.gameName}
                </span>
                {syncProgress.batchCurrent !== null && syncProgress.batchTotal !== null && (
                  <span className="rounded border border-vault-border bg-vault-card px-1.5 py-0.5 font-mono text-[11px] tabular-nums text-vault-muted">
                    {syncProgress.batchCurrent}/{syncProgress.batchTotal}
                  </span>
                )}
                {syncProgress.currentFile && (
                  <span
                    className="hidden min-w-0 truncate font-mono text-vault-subtle sm:inline"
                    title={syncProgress.currentFile}
                    translate="no"
                  >
                    {syncProgress.currentFile}
                  </span>
                )}
              </div>

              <div className="flex shrink-0 items-center gap-3 font-mono tabular-nums text-vault-muted">
                <span className="text-vault-ink">{syncProgress.percentage}%</span>
                <span>{syncProgress.speedText}</span>
                <span>ETA {syncProgress.etaText}</span>
              </div>
            </div>

            <Progress
              value={syncProgress.percentage}
              tone={syncProgress.operation === "RESTORE" ? "restore" : "sync"}
              label={`Progresso de ${syncProgress.gameName}`}
            />
          </div>
        </section>
      )}

      <main
        id="main-content"
        className="mx-auto w-full max-w-7xl space-y-6 px-6 py-6"
      >
        {feedback && (
          <div
            aria-live="polite"
            className="flex items-center justify-between gap-3 rounded-lg border border-vault-border bg-vault-card px-4 py-2.5 text-sm"
          >
            <span
              className={
                feedback.kind === "error"
                  ? "text-status-error"
                  : feedback.kind === "success"
                    ? "text-status-synced"
                    : "text-vault-body"
              }
            >
              {feedback.text}
            </span>
            <button
              type="button"
              onClick={clearFeedback}
              aria-label="Dispensar aviso"
              className="rounded p-1 text-vault-muted transition-colors hover:bg-vault-elevated hover:text-vault-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/40"
            >
              <X className="h-4 w-4" aria-hidden="true" />
            </button>
          </div>
        )}

        {config.games.length > 0 && (
          <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
            <div className="relative w-full max-w-sm">
              <Search
                className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-vault-subtle"
                aria-hidden="true"
              />
              <Input
                aria-label="Filtrar pastas monitoradas"
                name="gameSearch"
                autoComplete="off"
                placeholder="Filtrar por nome ou caminho…"
                value={searchQuery}
                onChange={(event) => setSearchQuery(event.target.value)}
                className="pl-9"
              />
            </div>
            <p className="text-xs tabular-nums text-vault-subtle">
              Exibindo {filteredGames.length} de {config.games.length} {config.games.length === 1 ? "pasta" : "pastas"}
            </p>
          </div>
        )}

        {isLoadingInitial ? (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3">
            {[1, 2, 3].map((skeletonKey) => (
              <div
                key={skeletonKey}
                className="h-48 animate-pulse rounded-xl border border-vault-border bg-vault-card motion-reduce:animate-none"
              />
            ))}
          </div>
        ) : config.games.length === 0 ? (
          <section className="flex flex-col items-center justify-center rounded-2xl border border-dashed border-vault-border bg-vault-surface/50 px-6 py-16 text-center">
            <div className="flex h-12 w-12 items-center justify-center rounded-xl border border-vault-border bg-vault-card text-status-synced">
              <ShieldCheck className="h-6 w-6" aria-hidden="true" />
            </div>
            <h2 className="mt-4 text-lg font-semibold tracking-tight text-vault-ink">
              Nenhuma pasta monitorada ainda
            </h2>
            <p className="mt-1.5 max-w-md text-sm text-vault-muted">
              Adicione diretórios locais (projetos, documentos, arquivos de configuração ou saves) para iniciar backups automáticos com histórico na nuvem via rclone.
            </p>
            <div className="mt-6 flex flex-wrap items-center justify-center gap-3">
              <Button variant="default" onClick={handleOpenAddModal}>
                <Plus className="h-4 w-4" aria-hidden="true" />
                Adicionar Primeira Pasta
              </Button>
              <Button variant="secondary" onClick={() => setLudusaviOpen(true)}>
                <ScanSearch className="h-4 w-4" aria-hidden="true" />
                Importar via Ludusavi
              </Button>
            </div>
          </section>
        ) : filteredGames.length === 0 ? (
          <div className="rounded-xl border border-vault-border bg-vault-surface p-10 text-center text-sm text-vault-muted">
            Nenhuma pasta corresponde ao filtro atual.
          </div>
        ) : (
          <section
            aria-label="Pastas monitoradas"
            className="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3"
          >
            {filteredGames.map((game) => (
              <GameCard
                key={game.id}
                game={game}
                isBusy={Boolean(busyGameIds[game.id]) || isCheckingAll || isSyncingAll}
                activeProgress={syncProgress?.gameId === game.id ? syncProgress : null}
                onSyncClick={syncGame}
                onCheckClick={checkGameStatus}
                onRestoreClick={(selectedGame) =>
                  setPendingConfirmation({ kind: "restore", game: selectedGame })
                }
                onOpenFolderClick={openLocalFolder}
                onEditClick={handleOpenEditModal}
                onRemoveClick={(selectedGame) =>
                  setPendingConfirmation({ kind: "remove", game: selectedGame })
                }
                onToggleAutoSync={toggleGameAutoSync}
              />
            ))}
          </section>
        )}
      </main>

      <GameFormDialog
        open={formOpen}
        editingGame={editingGame}
        onOpenChange={setFormOpen}
        onSubmit={handleSubmitGameForm}
      />

      <LudusaviImportDialog
        open={ludusaviOpen}
        onOpenChange={setLudusaviOpen}
        onScan={scanLudusavi}
        onImport={importLudusaviGames}
      />

      <ConfirmActionDialog
        open={pendingConfirmation !== null}
        title={
          pendingConfirmation?.kind === "restore"
            ? `Restaurar arquivos de ${pendingConfirmation.game.name}?`
            : `Remover ${pendingConfirmation?.game.name ?? ""}?`
        }
        description={
          pendingConfirmation?.kind === "restore"
            ? "Os arquivos locais atuais serão salvos em ~/.local/share/savevault/local-backups antes de baixar a versão mais recente da nuvem."
            : "Esta pasta deixará de ser monitorada pelo SaveVault. Seus arquivos locais e backups na nuvem não serão apagados."
        }
        confirmLabel={
          pendingConfirmation?.kind === "restore"
            ? "Restaurar da Nuvem"
            : "Remover Pasta"
        }
        destructive={pendingConfirmation?.kind === "remove"}
        onOpenChange={(open) => {
          if (!open) {
            setPendingConfirmation(null);
          }
        }}
        onConfirm={handleConfirmPending}
      />

      <LogsDrawer
        open={logsOpen}
        logs={logs}
        onOpenChange={setLogsOpen}
        onClearLogs={clearLogs}
      />
    </div>
  );
}
