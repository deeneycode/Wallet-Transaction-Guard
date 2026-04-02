"use client";

import clsx from "clsx";
import { AlertTriangle, AlertOctagon, Info, ShieldCheck, ShieldAlert } from "lucide-react";
import type { RiskReport as RiskReportType, RiskSeverity, RiskWarning } from "@/lib/types";
import { RiskBadge } from "./RiskBadge";

interface Props {
  report: RiskReportType;
}

const SEVERITY_CONFIG: Record<
  RiskSeverity,
  { icon: React.ElementType; text: string; bg: string; border: string }
> = {
  low: {
    icon: Info,
    text: "text-emerald-700 dark:text-emerald-400",
    bg: "bg-emerald-50 dark:bg-emerald-950/30",
    border: "border-emerald-200 dark:border-emerald-800",
  },
  medium: {
    icon: AlertTriangle,
    text: "text-amber-700 dark:text-amber-400",
    bg: "bg-amber-50 dark:bg-amber-950/30",
    border: "border-amber-200 dark:border-amber-800",
  },
  high: {
    icon: ShieldAlert,
    text: "text-orange-700 dark:text-orange-400",
    bg: "bg-orange-50 dark:bg-orange-950/30",
    border: "border-orange-200 dark:border-orange-800",
  },
  critical: {
    icon: AlertOctagon,
    text: "text-red-700 dark:text-red-400",
    bg: "bg-red-50 dark:bg-red-950/30",
    border: "border-red-200 dark:border-red-800",
  },
};

function WarningRow({ warning }: { warning: RiskWarning }) {
  const cfg = SEVERITY_CONFIG[warning.severity];
  const Icon = cfg.icon;

  return (
    <div className={clsx("flex gap-3 p-3.5 rounded-xl border", cfg.bg, cfg.border)}>
      <Icon className={clsx("w-4 h-4 mt-0.5 shrink-0", cfg.text)} />
      <div className="space-y-0.5 min-w-0">
        <div className="flex items-center gap-2 flex-wrap">
          <span className={clsx("text-xs font-mono font-semibold uppercase", cfg.text)}>
            {warning.code}
          </span>
          <span className={clsx("text-xs font-semibold", cfg.text)}>
            +{warning.score_contribution} pts
          </span>
        </div>
        <p className="text-sm text-slate-600 dark:text-slate-300 leading-snug">
          {warning.message}
        </p>
      </div>
    </div>
  );
}

export function RiskReport({ report }: Props) {
  const isClean = report.warnings.length === 0;

  return (
    <section className="rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 overflow-hidden">
      <div className="px-5 py-4 border-b border-slate-200 dark:border-slate-700 flex items-center justify-between gap-4">
        <div>
          <h2 className="font-semibold">Risk Report</h2>
          <p className="text-sm text-slate-500 dark:text-slate-400 mt-0.5">
            {report.summary}
          </p>
        </div>
        <RiskBadge score={report.risk_score} severity={report.severity} large />
      </div>

      <div className="p-5 space-y-3">
        {isClean ? (
          <div className="flex items-center gap-3 p-4 rounded-xl bg-emerald-50 dark:bg-emerald-950/30 border border-emerald-200 dark:border-emerald-800">
            <ShieldCheck className="w-5 h-5 text-emerald-500" />
            <div>
              <p className="text-sm font-semibold text-emerald-700 dark:text-emerald-400">
                No warnings detected
              </p>
              <p className="text-xs text-emerald-600 dark:text-emerald-500 mt-0.5">
                All programs are known. Transaction looks routine.
              </p>
            </div>
          </div>
        ) : (
          <>
            <p className="text-xs text-slate-500 dark:text-slate-400 font-medium uppercase tracking-wide">
              {report.warnings.length} warning{report.warnings.length !== 1 ? "s" : ""} found
            </p>
            <div className="space-y-2">
              {/* Sort warnings by contribution descending */}
              {[...report.warnings]
                .sort((a, b) => b.score_contribution - a.score_contribution)
                .map((w, i) => (
                  <WarningRow key={i} warning={w} />
                ))}
            </div>
          </>
        )}
      </div>
    </section>
  );
}
