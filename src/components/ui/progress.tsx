"use client";

import { cn } from "@/lib/utils";

interface ProgressProps {
  readonly value: number;
  readonly label: string;
  readonly tone?: "sync" | "restore";
  readonly className?: string;
}

export function Progress({
  value,
  label,
  tone = "sync",
  className,
}: ProgressProps) {
  const clamped = Math.max(0, Math.min(100, Math.round(value)));
  const fillClasses =
    tone === "restore"
      ? "[&::-webkit-progress-value]:bg-status-cloud [&::-moz-progress-bar]:bg-status-cloud"
      : "[&::-webkit-progress-value]:bg-status-synced [&::-moz-progress-bar]:bg-status-synced";

  return (
    <progress
      value={clamped}
      max={100}
      aria-label={label}
      className={cn(
        "block h-1.5 w-full appearance-none overflow-hidden rounded-full bg-vault-elevated [&::-webkit-progress-bar]:rounded-full [&::-webkit-progress-bar]:bg-vault-elevated [&::-webkit-progress-value]:rounded-full [&::-webkit-progress-value]:transition-[width] [&::-webkit-progress-value]:duration-300 motion-reduce:[&::-webkit-progress-value]:transition-none",
        fillClasses,
        className,
      )}
    />
  );
}
