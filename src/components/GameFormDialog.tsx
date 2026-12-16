"use client";

import {
  FolderPlus,
  ImageIcon,
  Loader2,
  Plus,
  Sparkles,
  Trash2,
} from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import type { GameEntry, GameInput, SteamCoverMatch } from "@/domain/types";
import {
  pickLocalCoverFile,
  pickLocalDirectory,
  resolveCoverImageSource,
  saveVaultApi,
} from "@/services/api";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";

interface GameFormDialogProps {
  readonly open: boolean;
  readonly editingGame: GameEntry | null;
  readonly onOpenChange: (open: boolean) => void;
  readonly onSubmit: (input: GameInput, editingGameId: string | null) => Promise<void>;
}

export function GameFormDialog({
  open,
  editingGame,
  onOpenChange,
  onSubmit,
}: GameFormDialogProps) {
  const [name, setName] = useState("");
  const [savePaths, setSavePaths] = useState<string[]>([""]);
  const [coverUrl, setCoverUrl] = useState("");
  const [autoSync, setAutoSync] = useState(true);
  const [steamMatches, setSteamMatches] = useState<SteamCoverMatch[]>([]);
  const [isSearchingSteam, setIsSearchingSteam] = useState(false);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [formError, setFormError] = useState<string | null>(null);
  const [previewFailed, setPreviewFailed] = useState(false);

  useEffect(() => {
    if (!open) {
      return;
    }
    if (editingGame) {
      setName(editingGame.name);
      setSavePaths(
        editingGame.savePaths.length > 0 ? [...editingGame.savePaths] : [""],
      );
      setCoverUrl(editingGame.coverUrl ?? "");
      setAutoSync(editingGame.autoSync);
    } else {
      setName("");
      setSavePaths([""]);
      setCoverUrl("");
      setAutoSync(true);
    }
    setSteamMatches([]);
    setFormError(null);
    setPreviewFailed(false);
  }, [editingGame, open]);

  const handleAddPathSlot = () => {
    setSavePaths((previous) => [...previous, ""]);
  };

  const handleUpdatePathSlot = (targetIndex: number, value: string) => {
    setSavePaths((previous) =>
      previous.map((item, itemIndex) =>
        itemIndex === targetIndex ? value : item,
      ),
    );
  };

  const handleRemovePathSlot = (targetIndex: number) => {
    setSavePaths((previous) => {
      if (previous.length <= 1) {
        return [""];
      }
      return previous.filter((_, itemIndex) => itemIndex !== targetIndex);
    });
  };

  const handleBrowsePathSlot = async (targetIndex: number) => {
    const selected = await pickLocalDirectory();
    if (selected) {
      handleUpdatePathSlot(targetIndex, selected);
    }
  };

  const handleBrowseCoverFile = async () => {
    const selected = await pickLocalCoverFile();
    if (selected) {
      setCoverUrl(selected);
      setPreviewFailed(false);
    }
  };

  const handleSearchSteamCover = async () => {
    const trimmedName = name.trim();
    if (!trimmedName) {
      setFormError("Informe o nome do perfil antes de buscar a capa na Steam.");
      return;
    }
    setFormError(null);
    setIsSearchingSteam(true);
    try {
      const matches = await saveVaultApi.searchSteamCover(trimmedName);
      setSteamMatches(matches);
      if (matches.length === 0) {
        setFormError("Nenhuma capa encontrada na Steam para este título.");
        return;
      }
      setCoverUrl(matches[0].coverUrl);
      setPreviewFailed(false);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      setFormError(message);
    } finally {
      setIsSearchingSteam(false);
    }
  };

  const handleFormSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const trimmedName = name.trim();
    const validPaths = savePaths
      .map((pathText) => pathText.trim())
      .filter((pathText) => pathText.length > 0);

    if (!trimmedName) {
      setFormError("O nome da pasta ou perfil é obrigatório.");
      return;
    }
    if (validPaths.length === 0) {
      setFormError("Informe pelo menos um caminho local.");
      return;
    }

    setFormError(null);
    setIsSubmitting(true);
    try {
      await onSubmit(
        {
          name: trimmedName,
          savePaths: validPaths,
          coverUrl: coverUrl.trim() ? coverUrl.trim() : null,
          autoSync,
        },
        editingGame ? editingGame.id : null,
      );
      onOpenChange(false);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      setFormError(message);
    } finally {
      setIsSubmitting(false);
    }
  };

  const resolvedPreview = resolveCoverImageSource(coverUrl.trim() || null);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>
            {editingGame ? `Editar ${editingGame.name}` : "Adicionar Pasta"}
          </DialogTitle>
          <DialogDescription>
            Cadastre um perfil com uma ou mais pastas locais (projetos, documentos, configurações ou saves) para sincronização e backup automático em nuvem.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleFormSubmit} className="mt-5 space-y-4">
          <div className="space-y-1.5">
            <label
              htmlFor="game-name-input"
              className="block text-xs font-medium text-vault-body"
            >
              Nome da pasta / perfil
            </label>
            <Input
              id="game-name-input"
              name="gameName"
              autoComplete="off"
              placeholder="Ex.: Documentos, Dotfiles ou Projetos…"
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-xs font-medium text-vault-body">
                Caminhos das pastas locais
              </span>
              <Button
                type="button"
                variant="ghost"
                size="sm"
                onClick={handleAddPathSlot}
              >
                <Plus className="h-3.5 w-3.5" aria-hidden="true" />
                Adicionar caminho
              </Button>
            </div>

            <div className="space-y-2">
              {savePaths.map((pathValue, pathIndex) => (
                <div key={`save-path-slot-${pathIndex}`} className="flex items-center gap-2">
                  <Input
                    aria-label={`Caminho local ${pathIndex + 1}`}
                    name={`savePath_${pathIndex}`}
                    autoComplete="off"
                    spellCheck={false}
                    placeholder="/home/usuario/Documentos/Projetos ou C:\Users\usuario\Documents\Projetos…"
                    value={pathValue}
                    onChange={(event) =>
                      handleUpdatePathSlot(pathIndex, event.target.value)
                    }
                    className="font-mono text-xs"
                  />
                  <Button
                    type="button"
                    variant="secondary"
                    size="icon"
                    onClick={() => handleBrowsePathSlot(pathIndex)}
                    aria-label={`Selecionar pasta ${pathIndex + 1} no sistema`}
                    title="Procurar pasta"
                  >
                    <FolderPlus className="h-4 w-4" aria-hidden="true" />
                  </Button>
                  {savePaths.length > 1 && (
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon"
                      onClick={() => handleRemovePathSlot(pathIndex)}
                      aria-label={`Remover caminho ${pathIndex + 1}`}
                      title="Remover caminho"
                      className="hover:text-status-error"
                    >
                      <Trash2 className="h-4 w-4" aria-hidden="true" />
                    </Button>
                  )}
                </div>
              ))}
            </div>
          </div>

          <div className="space-y-2">
            <label
              htmlFor="game-cover-input"
              className="block text-xs font-medium text-vault-body"
            >
              Imagem de capa (URL, arquivo local ou Steam — opcional)
            </label>

            <div className="flex items-center gap-2">
              <Input
                id="game-cover-input"
                name="coverUrl"
                autoComplete="off"
                spellCheck={false}
                placeholder="https://shared.akamai.steamstatic.com/…"
                value={coverUrl}
                onChange={(event) => {
                  setCoverUrl(event.target.value);
                  setPreviewFailed(false);
                }}
              />
              <Button
                type="button"
                variant="secondary"
                size="icon"
                onClick={handleBrowseCoverFile}
                aria-label="Selecionar arquivo de capa local"
                title="Escolher arquivo local"
              >
                <ImageIcon className="h-4 w-4" aria-hidden="true" />
              </Button>
              <Button
                type="button"
                variant="secondary"
                size="sm"
                disabled={isSearchingSteam}
                onClick={handleSearchSteamCover}
              >
                {isSearchingSteam ? (
                  <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
                ) : (
                  <Sparkles className="h-3.5 w-3.5" aria-hidden="true" />
                )}
                Buscar capa na Steam
              </Button>
            </div>

            {steamMatches.length > 1 && (
              <div className="flex flex-wrap gap-1.5 pt-1">
                {steamMatches.map((match) => (
                  <button
                    key={match.appId}
                    type="button"
                    onClick={() => {
                      setCoverUrl(match.coverUrl);
                      setPreviewFailed(false);
                    }}
                    className="rounded-md border border-vault-border bg-vault-surface px-2 py-1 text-xs text-vault-body transition-colors hover:border-vault-border-strong hover:text-vault-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/40"
                  >
                    {match.name}
                  </button>
                ))}
              </div>
            )}

            {resolvedPreview && !previewFailed && (
              <div className="flex items-center gap-3 rounded-lg border border-vault-border bg-vault-surface p-2.5">
                <img
                  src={resolvedPreview}
                  alt="Pré-visualização da capa"
                  width={48}
                  height={68}
                  onError={() => setPreviewFailed(true)}
                  className="h-16 w-12 rounded object-cover"
                />
                <span className="truncate font-mono text-xs text-vault-muted">
                  Pré-visualização carregada
                </span>
              </div>
            )}
          </div>

          <div className="flex items-center justify-between rounded-lg border border-vault-border bg-vault-surface px-3.5 py-2.5">
            <div>
              <label
                htmlFor="game-autosync-switch"
                className="cursor-pointer text-sm font-medium text-vault-ink"
              >
                Monitoramento e sync automático
              </label>
              <p className="text-xs text-vault-muted">
                Envia automaticamente 5s após detectar alterações nos arquivos locais.
              </p>
            </div>
            <Switch
              id="game-autosync-switch"
              checked={autoSync}
              onCheckedChange={setAutoSync}
              aria-label="Ativar sincronização automática para esta pasta"
            />
          </div>

          {formError && (
            <p
              role="alert"
              className="rounded-md border border-status-error/30 bg-status-error/10 px-3 py-2 text-xs text-status-error"
            >
              {formError}
            </p>
          )}

          <div className="flex justify-end gap-2 pt-2">
            <Button
              type="button"
              variant="ghost"
              onClick={() => onOpenChange(false)}
            >
              Cancelar
            </Button>
            <Button type="submit" variant="default" disabled={isSubmitting}>
              {isSubmitting && (
                <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
              )}
              {isSubmitting
                ? "Salvando…"
                : editingGame
                  ? "Salvar Alterações"
                  : "Adicionar Pasta"}
            </Button>
          </div>
        </form>
      </DialogContent>
    </Dialog>
  );
}
