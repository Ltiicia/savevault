"use client";

import { CheckCircle2, Loader2, ScanSearch } from "lucide-react";
import { useEffect, useState } from "react";
import type { LudusaviDiscoveredGame, LudusaviScanResult } from "@/domain/types";
import { formatShortPath } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

interface LudusaviImportDialogProps {
  readonly open: boolean;
  readonly onOpenChange: (open: boolean) => void;
  readonly onScan: () => Promise<LudusaviScanResult>;
  readonly onImport: (games: readonly LudusaviDiscoveredGame[]) => Promise<void>;
}

export function LudusaviImportDialog({
  open,
  onOpenChange,
  onScan,
  onImport,
}: LudusaviImportDialogProps) {
  const [scanResult, setScanResult] = useState<LudusaviScanResult | null>(null);
  const [selectedNames, setSelectedNames] = useState<Record<string, boolean>>({});
  const [isScanning, setIsScanning] = useState(false);
  const [isImporting, setIsImporting] = useState(false);
  const [scanError, setScanError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    let active = true;

    async function runScan() {
      setIsScanning(true);
      setScanError(null);
      try {
        const result = await onScan();
        if (!active) {
          return;
        }
        setScanResult(result);
        const initialSelection: Record<string, boolean> = {};
        for (const discovered of result.games) {
          if (!discovered.alreadyTracked) {
            initialSelection[discovered.name] = true;
          }
        }
        setSelectedNames(initialSelection);
      } catch (error) {
        if (active) {
          setScanError(error instanceof Error ? error.message : String(error));
        }
      } finally {
        if (active) {
          setIsScanning(false);
        }
      }
    }

    void runScan();

    return () => {
      active = false;
    };
  }, [onScan, open]);

  const toggleGameSelection = (gameName: string) => {
    setSelectedNames((previous) => ({
      ...previous,
      [gameName]: !previous[gameName],
    }));
  };

  const selectedList = (scanResult?.games ?? []).filter(
    (discovered) => !discovered.alreadyTracked && Boolean(selectedNames[discovered.name]),
  );

  const handleConfirmImport = async () => {
    if (selectedList.length === 0) {
      return;
    }
    setIsImporting(true);
    try {
      await onImport(selectedList);
      onOpenChange(false);
    } catch (error) {
      setScanError(error instanceof Error ? error.message : String(error));
    } finally {
      setIsImporting(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Importar Perfis de Jogos via Ludusavi</DialogTitle>
          <DialogDescription>
            Recurso opcional para perfis de jogos: detecta automaticamente diretórios de saves instalados no Linux.
          </DialogDescription>
        </DialogHeader>

        <div className="mt-4 space-y-4">
          {isScanning && (
            <div className="flex items-center justify-center gap-2.5 rounded-lg border border-vault-border bg-vault-surface py-10 text-sm text-vault-muted">
              <Loader2 className="h-4 w-4 animate-spin motion-reduce:animate-none" aria-hidden="true" />
              Executando ludusavi backup --preview --api…
            </div>
          )}

          {!isScanning && scanError && (
            <p className="rounded-md border border-status-error/30 bg-status-error/10 p-3 text-xs text-status-error">
              {scanError}
            </p>
          )}

          {!isScanning && scanResult && !scanResult.available && (
            <div className="rounded-lg border border-vault-border bg-vault-surface p-4 text-sm text-vault-muted">
              <p className="font-medium text-vault-ink">Ludusavi não encontrado no PATH</p>
              <p className="mt-1 text-xs text-vault-muted">
                Instale o binário <code className="font-mono text-vault-body">ludusavi</code> no sistema para importar perfis de jogos automaticamente, ou adicione qualquer pasta manualmente.
              </p>
            </div>
          )}

          {!isScanning && scanResult?.available && scanResult.games.length === 0 && (
            <div className="flex flex-col items-center gap-2 rounded-lg border border-vault-border bg-vault-surface py-8 text-center">
              <ScanSearch className="h-6 w-6 text-vault-subtle" aria-hidden="true" />
              <p className="text-sm text-vault-muted">{scanResult.rawMessage}</p>
            </div>
          )}

          {!isScanning && scanResult?.available && scanResult.games.length > 0 && (
            <div className="max-h-72 space-y-2 overflow-y-auto pr-1">
              {scanResult.games.map((discovered) => {
                const isChecked = Boolean(selectedNames[discovered.name]);
                return (
                  <label
                    key={discovered.name}
                    className="flex cursor-pointer items-start gap-3 rounded-lg border border-vault-border bg-vault-surface p-3 transition-colors hover:border-vault-border-strong"
                  >
                    <input
                      type="checkbox"
                      checked={discovered.alreadyTracked ? true : isChecked}
                      disabled={discovered.alreadyTracked}
                      onChange={() => toggleGameSelection(discovered.name)}
                      className="mt-0.5 h-4 w-4 accent-status-synced"
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-2">
                        <span className="truncate text-sm font-medium text-vault-ink">
                          {discovered.name}
                        </span>
                        {discovered.alreadyTracked && (
                          <span className="inline-flex shrink-0 items-center gap-1 text-xs text-status-synced">
                            <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
                            Já cadastrado
                          </span>
                        )}
                      </div>
                      <p className="mt-1 truncate font-mono text-xs text-vault-muted">
                        {discovered.savePaths.map(formatShortPath).join(" • ")}
                      </p>
                    </div>
                  </label>
                );
              })}
            </div>
          )}

          <div className="flex justify-end gap-2 pt-2">
            <Button variant="ghost" onClick={() => onOpenChange(false)}>
              Fechar
            </Button>
            <Button
              variant="default"
              disabled={isScanning || isImporting || selectedList.length === 0}
              onClick={handleConfirmImport}
            >
              {isImporting && (
                <Loader2 className="h-3.5 w-3.5 animate-spin motion-reduce:animate-none" aria-hidden="true" />
              )}
              {isImporting
                ? "Importando…"
                : `Importar ${selectedList.length} selecionado(s)`}
            </Button>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
