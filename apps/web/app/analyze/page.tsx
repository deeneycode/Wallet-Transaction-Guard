"use client";

import { useEffect, useState } from "react";
import { useRouter } from "next/navigation";
import { analyzeTransaction } from "@/lib/api";
import type { AnalysisResult, AnalyzeRequest } from "@/lib/types";
import { RiskBadge } from "@/components/RiskBadge";
import { RiskReport } from "@/components/RiskReport";
import { InstructionList } from "@/components/InstructionList";
import { SimulationPanel } from "@/components/SimulationPanel";
import { ArrowLeft, RefreshCw, Loader2 } from "lucide-react";
import Link from "next/link";

export default function AnalyzePage() {
  const router = useRouter();
  const [result, setResult] = useState<AnalysisResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const raw = sessionStorage.getItem("txguard:pending");
    if (!raw) {
      router.replace("/");
      return;
    }

    let req: AnalyzeRequest;
    try {
      req = JSON.parse(raw) as AnalyzeRequest;
    } catch {
      router.replace("/");
      return;
    }

    analyzeTransaction(req)
      .then((data) => {
        setResult(data);
        setLoading(false);
      })
      .catch((e) => {
        setError(e instanceof Error ? e.message : "Analysis failed");
        setLoading(false);
      });
  }, [router]);

  if (loading) {
    return (
      <div className="flex flex-col items-center justify-center gap-4 min-h-[40vh]">
        <Loader2 className="w-10 h-10 animate-spin text-sky-500" />
        <p className="text-slate-500 dark:text-slate-400 text-sm">
          Decoding, simulating, and analyzing…
        </p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="space-y-6 max-w-2xl mx-auto">
        <Link href="/" className="inline-flex items-center gap-1.5 text-sm text-slate-500 hover:text-slate-900 dark:hover:text-slate-100 transition-colors">
          <ArrowLeft className="w-4 h-4" />
          Back
        </Link>
        <div className="rounded-xl border border-red-200 dark:border-red-800 bg-red-50 dark:bg-red-950/30 p-6 space-y-3">
          <h2 className="font-semibold text-red-700 dark:text-red-400">Analysis failed</h2>
          <p className="text-sm text-red-600 dark:text-red-300">{error}</p>
          <button
            onClick={() => router.push("/")}
            className="inline-flex items-center gap-1.5 text-sm font-medium text-sky-600 hover:underline"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Try again
          </button>
        </div>
      </div>
    );
  }

  if (!result) return null;

  const { transaction, simulation, risk_report } = result;

  return (
    <div className="space-y-8 animate-fade-in">
      {/* Header */}
      <div className="flex items-start justify-between flex-wrap gap-4">
        <div className="space-y-1">
          <Link href="/" className="inline-flex items-center gap-1.5 text-sm text-slate-500 hover:text-slate-900 dark:hover:text-slate-100 transition-colors">
            <ArrowLeft className="w-4 h-4" />
            New analysis
          </Link>
          <h1 className="text-2xl font-bold">Transaction Report</h1>
          <p className="text-sm text-slate-500 dark:text-slate-400 font-mono">
            {transaction.version.toUpperCase()} •{" "}
            {transaction.instructions.length} instruction{transaction.instructions.length !== 1 ? "s" : ""} •{" "}
            {transaction.accounts.length} accounts
          </p>
        </div>
        <RiskBadge
          score={risk_report.risk_score}
          severity={risk_report.severity}
          large
        />
      </div>

      {/* Blockhash */}
      <div className="rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 px-5 py-3 flex items-center gap-3">
        <span className="text-xs font-medium text-slate-400 uppercase tracking-wide shrink-0">Blockhash</span>
        <span className="font-mono text-xs text-slate-600 dark:text-slate-300 truncate">
          {transaction.recent_blockhash}
        </span>
      </div>

      {/* 3-column layout on large screens */}
      <div className="space-y-8">
        {/* Risk report — always first */}
        <RiskReport report={risk_report} />

        {/* Instructions */}
        <InstructionList instructions={transaction.instructions} />

        {/* Simulation */}
        <SimulationPanel simulation={simulation} />

        {/* Accounts table */}
        <section className="rounded-xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 overflow-hidden">
          <div className="px-5 py-4 border-b border-slate-200 dark:border-slate-700">
            <h2 className="font-semibold">Account keys ({transaction.accounts.length})</h2>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="bg-slate-50 dark:bg-slate-900/50 border-b border-slate-200 dark:border-slate-700">
                  <th className="text-left px-4 py-2.5 font-medium text-slate-500 text-xs uppercase tracking-wide">#</th>
                  <th className="text-left px-4 py-2.5 font-medium text-slate-500 text-xs uppercase tracking-wide">Pubkey</th>
                  <th className="text-left px-4 py-2.5 font-medium text-slate-500 text-xs uppercase tracking-wide">Signer</th>
                  <th className="text-left px-4 py-2.5 font-medium text-slate-500 text-xs uppercase tracking-wide">Writable</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-100 dark:divide-slate-800">
                {transaction.accounts.map((acc, i) => (
                  <tr key={i} className="hover:bg-slate-50 dark:hover:bg-slate-900/30 transition-colors">
                    <td className="px-4 py-2.5 text-slate-400 font-mono text-xs">{i}</td>
                    <td className="px-4 py-2.5 font-mono text-xs">
                      <a
                        href={`https://explorer.solana.com/address/${acc.pubkey}?cluster=devnet`}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="hover:text-sky-500 transition-colors"
                      >
                        {acc.pubkey}
                      </a>
                    </td>
                    <td className="px-4 py-2.5">
                      {acc.is_signer ? (
                        <span className="text-xs font-medium text-emerald-600 dark:text-emerald-400 bg-emerald-50 dark:bg-emerald-950/30 px-2 py-0.5 rounded-full">yes</span>
                      ) : (
                        <span className="text-xs text-slate-400">—</span>
                      )}
                    </td>
                    <td className="px-4 py-2.5">
                      {acc.is_writable ? (
                        <span className="text-xs font-medium text-sky-600 dark:text-sky-400 bg-sky-50 dark:bg-sky-950/30 px-2 py-0.5 rounded-full">yes</span>
                      ) : (
                        <span className="text-xs text-slate-400">—</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        {/* ALT lookups (v0 only) */}
        {transaction.address_table_lookups.length > 0 && (
          <section className="rounded-xl border border-amber-200 dark:border-amber-800 bg-amber-50 dark:bg-amber-950/20 p-5 space-y-3">
            <h2 className="font-semibold text-amber-700 dark:text-amber-400">
              Address Lookup Tables ({transaction.address_table_lookups.length})
            </h2>
            <p className="text-xs text-amber-600 dark:text-amber-500">
              This v0 transaction uses Address Lookup Tables. Additional accounts are loaded
              from these tables — verify each table address on the explorer.
            </p>
            <ul className="space-y-1.5">
              {transaction.address_table_lookups.map((atl, i) => (
                <li key={i} className="font-mono text-xs text-amber-700 dark:text-amber-300">
                  <a
                    href={`https://explorer.solana.com/address/${atl.account_key}`}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="hover:underline"
                  >
                    {atl.account_key}
                  </a>
                  <span className="text-amber-400 ml-2">
                    {atl.writable_indexes.length}W / {atl.readonly_indexes.length}R
                  </span>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
    </div>
  );
}
