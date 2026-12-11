"use client";

import { CheckCircle2, Trash2, XCircle } from "lucide-react";
import type { OperationLogEntry } from "@/domain/types";
import { formatTimestamp } from "@/lib/utils";
import { Button } from "@/components/ui/button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";

interface LogsDrawerProps {
  readonly open: boolean;
  readonly logs: readonly OperationLogEntry[];
  readonly onOpenChange: (open: boolean) => void;
  readonly onClearLogs: () => void;
}

export function LogsDrawer({
  open,
  logs,
  onOpenChange,
  onClearLogs,
}: LogsDrawerProps) {
  return (
    <Sheet open={open} onOpenChange={onOpenChange}>
      <SheetContent>
        <SheetHeader>
          <div className="flex items-center justify-between gap-4">
            <div>
              <SheetTitle>Histórico de Operações rclone</SheetTitle>
              <SheetDescription>
                Saída detalhada das verificações, backups e restaurações recentes.
              </SheetDescription>
            </div>
            <Button
              variant="secondary"
              size="sm"
              disabled={logs.length === 0}
              onClick={onClearLogs}
            >
              <Trash2 className="h-3.5 w-3.5" aria-hidden="true" />
              Limpar
            </Button>
          </div>
        </SheetHeader>

        <div className="flex-1 space-y-3 overflow-y-auto p-6">
          {logs.length === 0 ? (
            <div className="rounded-xl border border-vault-border bg-vault-card p-8 text-center text-sm text-vault-muted">
              Nenhuma operação registrada nesta sessão ainda.
            </div>
          ) : (
            logs.map((entry) => (
              <div
                key={entry.id}
                className="rounded-lg border border-vault-border bg-vault-card p-3.5"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    {entry.success ? (
                      <CheckCircle2 className="h-4 w-4 text-status-synced" aria-hidden="true" />
                    ) : (
                      <XCircle className="h-4 w-4 text-status-error" aria-hidden="true" />
                    )}
                    <span className="rounded bg-vault-elevated px-1.5 py-0.5 font-mono text-[11px] font-medium text-vault-ink">
                      {entry.action}
                    </span>
                    {entry.gameName && (
                      <span className="text-sm font-medium text-vault-ink">
                        {entry.gameName}
                      </span>
                    )}
                  </div>
                  <span className="font-mono text-xs tabular-nums text-vault-subtle">
                    {formatTimestamp(entry.timestamp)}
                  </span>
                </div>

                <p className="mt-2 font-mono text-xs text-vault-muted" translate="no">
                  {entry.command}
                </p>

                {entry.output && (
                  <pre className="mt-2 max-h-40 overflow-x-auto overflow-y-auto rounded-md border border-vault-border bg-vault-canvas p-2.5 font-mono text-[11px] leading-relaxed text-vault-body">
                    {entry.output}
                  </pre>
                )}
              </div>
            ))
          )}
        </div>
      </SheetContent>
    </Sheet>
  );
}
