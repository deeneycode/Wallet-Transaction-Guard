"use client";

import clsx from "clsx";
import type { RiskSeverity } from "@/lib/types";

interface Props {
  score: number;
  severity: RiskSeverity;
  large?: boolean;
}

const CONFIG: Record<
  RiskSeverity,
  { label: string; bar: string; text: string; bg: string; border: string; ring: string }
> = {
  low: {
    label: "Low Risk",
    bar: "bg-emerald-500",
    text: "text-emerald-700 dark:text-emerald-400",
    bg: "bg-emerald-50 dark:bg-emerald-950/40",
    border: "border-emerald-200 dark:border-emerald-800",
    ring: "ring-emerald-300 dark:ring-emerald-700",
  },
  medium: {
    label: "Medium Risk",
    bar: "bg-amber-400",
    text: "text-amber-700 dark:text-amber-400",
    bg: "bg-amber-50 dark:bg-amber-950/40",
    border: "border-amber-200 dark:border-amber-800",
    ring: "ring-amber-300 dark:ring-amber-700",
  },
  high: {
    label: "High Risk",
    bar: "bg-orange-500",
    text: "text-orange-700 dark:text-orange-400",
    bg: "bg-orange-50 dark:bg-orange-950/40",
    border: "border-orange-200 dark:border-orange-800",
    ring: "ring-orange-300 dark:ring-orange-700",
  },
  critical: {
    label: "Critical",
    bar: "bg-red-600",
    text: "text-red-700 dark:text-red-400",
    bg: "bg-red-50 dark:bg-red-950/40",
    border: "border-red-200 dark:border-red-800",
    ring: "ring-red-300 dark:ring-red-700",
  },
};

export function RiskBadge({ score, severity, large = false }: Props) {
  const cfg = CONFIG[severity];

  if (large) {
    return (
      <div
        className={clsx(
          "rounded-2xl border p-5 text-center space-y-2 min-w-[140px]",
          cfg.bg,
          cfg.border
        )}
      >
        <div className={clsx("text-4xl font-bold tabular-nums", cfg.text)}>
          {score}
          <span className="text-lg font-normal opacity-60">/100</span>
        </div>
        <div className={clsx("text-sm font-semibold", cfg.text)}>{cfg.label}</div>
        {/* Progress bar */}
        <div className="w-full h-1.5 rounded-full bg-black/10 dark:bg-white/10 overflow-hidden">
          <div
            className={clsx("h-full rounded-full transition-all", cfg.bar)}
            style={{ width: `${score}%` }}
          />
        </div>
      </div>
    );
  }

  return (
    <span
      className={clsx(
        "inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-semibold border",
        cfg.bg,
        cfg.text,
        cfg.border
      )}
    >
      <span className={clsx("w-2 h-2 rounded-full", cfg.bar)} />
      {cfg.label} · {score}
    </span>
  );
}
