"use client";

import { cva, type VariantProps } from "class-variance-authority";
import type { HTMLAttributes } from "react";
import { cn } from "@/lib/utils";

const badgeVariants = cva(
  "inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs font-medium tracking-tight",
  {
    variants: {
      variant: {
        synced:
          "border-status-synced/30 bg-status-synced/15 text-status-synced",
        pending:
          "border-status-pending/30 bg-status-pending/15 text-status-pending",
        cloudNewer:
          "border-status-cloud/30 bg-status-cloud/15 text-status-cloud",
        untracked:
          "border-vault-border bg-vault-elevated text-vault-muted",
        error:
          "border-status-error/30 bg-status-error/15 text-status-error",
      },
    },
    defaultVariants: {
      variant: "untracked",
    },
  },
);

export interface BadgeProps
  extends HTMLAttributes<HTMLSpanElement>,
    VariantProps<typeof badgeVariants> {}

export function Badge({ className, variant, ...props }: BadgeProps) {
  return (
    <span className={cn(badgeVariants({ variant, className }))} {...props} />
  );
}
