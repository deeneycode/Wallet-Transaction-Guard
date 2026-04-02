"use client";

import { useState } from "react";
import clsx from "clsx";
import { CheckCircle2, XCircle, Terminal, ChevronDown, ChevronUp, Zap } from "lucide-react";
import type { SimulationResult } from "@/lib/types";

interface Props {
  simulation: SimulationResult | null;
}

export function SimulationPanel({ simulation }: Props) {
  const [logsOpen, setLogsOpen] = useState(false);

  if (!simulation) {
    return (
      <section className="rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 p-5 flex items-center gap-3 text-slate-400">
        <Terminal className="w-4 h-4" />
        <span className="text-sm">Simulation was skipped or unavailable.</span>
      </section>
    );
  }

  return (
    <section className="rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 overflow-hidden">
      <div className="px-5 py-4 border-b border-slate-200 dark:border-slate-700 flex items-center justify-between gap-4">
        <h2 className="font-semibold flex items-center gap-2">
          <Terminal className="w-4 h-4 text-sky-500" />
          Simulation
        </h2>

        {/* Pass/fail pill */}
        <div
          className={clsx(
            "flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-semibold border",
            simulation.success
              ? "bg-emerald-50 dark:bg-emerald-950/30 text-emerald-700 dark:text-emerald-400 border-emerald-200 dark:border-emerald-800"
              : "bg-red-50 dark:bg-red-950/30 text-red-700 dark:text-red-400 border-red-200 dark:border-red-800"
          )}
        >
          {simulation.success ? (
            <CheckCircle2 className="w-3.5 h-3.5" />
          ) : (
            <XCircle className="w-3.5 h-3.5" />
          )}
          {simulation.success ? "Success" : "Failed"}
        </div>
      </div>

      <div className="p-5 space-y-4">
        {/* Error message */}
        {!simulation.success && simulation.error && (
          <div className="rounded-lg bg-red-50 dark:bg-red-950/30 border border-red-200 dark:border-red-800 px-4 py-3">
            <p className="text-xs font-medium text-red-500 uppercase tracking-wide mb-1">Error</p>
            <p className="text-sm text-red-700 dark:text-red-300 font-mono break-all">
              {simulation.error}
            </p>
          </div>
        )}

        {/* Compute units */}
        {simulation.units_consumed != null && (
          <div className="flex items-center gap-2 text-sm">
            <Zap className="w-4 h-4 text-amber-500" />
            <span className="text-slate-500 dark:text-slate-400">Compute units:</span>
            <span className="font-semibold font-mono">
              {simulation.units_consumed.toLocaleString()}
            </span>
            <span className="text-slate-400 text-xs">
              / 1,400,000
            </span>
            {/* Mini progress bar */}
            <div className="flex-1 h-1.5 rounded-full bg-slate-100 dark:bg-slate-700 overflow-hidden max-w-[120px]">
              <div
                className="h-full rounded-full bg-amber-400 transition-all"
                style={{ width: `${Math.min((simulation.units_consumed / 1_400_000) * 100, 100)}%` }}
              />
            </div>
          </div>
        )}

        {/* Logs */}
        {simulation.logs.length > 0 && (
          <div className="space-y-2">
            <button
              type="button"
              onClick={() => setLogsOpen((v) => !v)}
              className="flex items-center gap-2 text-sm font-medium text-slate-500 hover:text-slate-800 dark:hover:text-slate-200 transition-colors"
            >
              {logsOpen ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
              Logs ({simulation.logs.length} lines)
            </button>

            {logsOpen && (
              <div className="rounded-xl bg-slate-900 border border-slate-700 p-4 overflow-x-auto animate-fade-in">
                <pre className="text-xs text-slate-300 leading-relaxed whitespace-pre-wrap font-mono">
                  {simulation.logs.join("\n")}
                </pre>
              </div>
            )}
          </div>
        )}

        {/* Balance changes */}
        {simulation.balance_changes.length > 0 && (
          <div className="space-y-2">
            <p className="text-xs font-medium text-slate-400 uppercase tracking-wide">Balance Changes</p>
            <div className="space-y-1">
              {simulation.balance_changes.map((change, i) => {
                const solDelta = change.delta / 1e9;
                const positive = change.delta > 0;
                return (
                  <div
                    key={i}
                    className="flex items-center gap-3 text-sm rounded-lg bg-slate-50 dark:bg-slate-900/50 px-3 py-2"
                  >
                    <span className="font-mono text-xs text-slate-500 truncate flex-1">
                      {change.account}
                    </span>
                    <span
                      className={clsx(
                        "font-mono text-xs font-semibold tabular-nums",
                        positive
                          ? "text-emerald-600 dark:text-emerald-400"
                          : "text-red-600 dark:text-red-400"
                      )}
                    >
                      {positive ? "+" : ""}
                      {solDelta.toFixed(6)} SOL
                    </span>
                  </div>
                );
              })}
            </div>
          </div>
        )}

        {simulation.logs.length === 0 && simulation.balance_changes.length === 0 && simulation.success && (
          <p className="text-sm text-slate-400 italic">No logs returned by the RPC.</p>
        )}
      </div>
    </section>
  );
}
