"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { ShieldCheck, Zap, AlertTriangle, ArrowRight } from "lucide-react";
import { TransactionInput } from "@/components/TransactionInput";

const FEATURES = [
  {
    icon: ShieldCheck,
    title: "Risk Analysis",
    desc: "Heuristic scoring engine flags unknown programs, authority changes, unlimited approvals, and more.",
    color: "text-emerald-500",
    bg: "bg-emerald-50 dark:bg-emerald-950/30",
  },
  {
    icon: Zap,
    title: "Live Simulation",
    desc: "Calls simulateTransaction on your chosen RPC — see logs and error messages before you sign.",
    color: "text-sky-500",
    bg: "bg-sky-50 dark:bg-sky-950/30",
  },
  {
    icon: AlertTriangle,
    title: "Instruction Decoding",
    desc: "Parses System, SPL Token, ATA, and Compute Budget instructions into human-readable actions.",
    color: "text-amber-500",
    bg: "bg-amber-50 dark:bg-amber-950/30",
  },
];

export default function HomePage() {
  const router = useRouter();
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleAnalyze(txBase64: string, rpcUrl: string, simulate: boolean) {
    setError(null);
    setLoading(true);
    try {
      // Store params in sessionStorage for the analyze page to pick up
      sessionStorage.setItem(
        "txguard:pending",
        JSON.stringify({ transaction: txBase64, rpc_url: rpcUrl, simulate })
      );
      router.push("/analyze");
    } catch (e) {
      setError(e instanceof Error ? e.message : "Unknown error");
      setLoading(false);
    }
  }

  return (
    <div className="space-y-16">
      {/* Hero */}
      <section className="text-center space-y-4 pt-4">
        <div className="inline-flex items-center gap-2 rounded-full bg-sky-100 dark:bg-sky-900/40 px-4 py-1.5 text-sm font-medium text-sky-700 dark:text-sky-300">
          <ShieldCheck className="w-4 h-4" />
          Solana Transaction Safety Scanner
        </div>
        <h1 className="text-4xl sm:text-5xl font-bold tracking-tight">
          Know what you&apos;re signing
        </h1>
        <p className="max-w-xl mx-auto text-lg text-slate-500 dark:text-slate-400">
          Paste a base64-encoded Solana transaction. We decode every instruction,
          run a risk analysis, and simulate it on-chain — all before you sign.
        </p>
      </section>

      {/* Input card */}
      <section>
        <div className="rounded-2xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 shadow-sm p-6 sm:p-8">
          <h2 className="text-lg font-semibold mb-4 flex items-center gap-2">
            <span className="w-6 h-6 rounded-full bg-sky-500 text-white text-xs flex items-center justify-center font-bold">1</span>
            Paste transaction
          </h2>
          <TransactionInput onAnalyze={handleAnalyze} loading={loading} />
          {error && (
            <div className="mt-4 rounded-lg bg-red-50 dark:bg-red-950/30 border border-red-200 dark:border-red-800 p-4 text-sm text-red-700 dark:text-red-400">
              {error}
            </div>
          )}
        </div>
      </section>

      {/* Feature cards */}
      <section>
        <h2 className="text-xl font-semibold mb-6 text-center">What we check</h2>
        <div className="grid sm:grid-cols-3 gap-4">
          {FEATURES.map(({ icon: Icon, title, desc, color, bg }) => (
            <div
              key={title}
              className={`rounded-xl border border-slate-200 dark:border-slate-700 ${bg} p-5 space-y-3`}
            >
              <div className={`w-9 h-9 rounded-lg bg-white dark:bg-slate-800 flex items-center justify-center shadow-sm`}>
                <Icon className={`w-5 h-5 ${color}`} />
              </div>
              <h3 className="font-semibold">{title}</h3>
              <p className="text-sm text-slate-500 dark:text-slate-400 leading-relaxed">{desc}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Risk categories reference */}
      <section className="rounded-2xl border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 p-6">
        <h2 className="text-lg font-semibold mb-4">Risk score reference</h2>
        <div className="grid sm:grid-cols-4 gap-3">
          {[
            { label: "Low", range: "0–30", color: "bg-emerald-500", text: "text-emerald-700 dark:text-emerald-400", desc: "Standard transaction with known programs" },
            { label: "Medium", range: "31–59", color: "bg-amber-400", text: "text-amber-700 dark:text-amber-400", desc: "Large transfers or new account creation" },
            { label: "High", range: "60–84", color: "bg-orange-500", text: "text-orange-700 dark:text-orange-400", desc: "Unknown programs or authority changes" },
            { label: "Critical", range: "85–100", color: "bg-red-600", text: "text-red-700 dark:text-red-400", desc: "Failed simulation or unlimited approvals" },
          ].map(({ label, range, color, text, desc }) => (
            <div key={label} className="space-y-2">
              <div className="flex items-center gap-2">
                <span className={`w-3 h-3 rounded-full ${color}`} />
                <span className={`font-semibold text-sm ${text}`}>{label}</span>
                <span className="text-xs text-slate-400 ml-auto font-mono">{range}</span>
              </div>
              <p className="text-xs text-slate-500 dark:text-slate-400">{desc}</p>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
