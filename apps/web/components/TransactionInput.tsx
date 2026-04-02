"use client";

import { useState } from "react";
import { Loader2, Search, ChevronDown, ChevronUp } from "lucide-react";
import clsx from "clsx";

const RPC_PRESETS: { label: string; url: string }[] = [
  { label: "Mainnet Beta", url: "https://api.mainnet-beta.solana.com" },
  { label: "Devnet",       url: "https://api.devnet.solana.com" },
  { label: "Testnet",      url: "https://api.testnet.solana.com" },
];

interface Props {
  onAnalyze: (tx: string, rpcUrl: string, simulate: boolean) => void;
  loading: boolean;
}

export function TransactionInput({ onAnalyze, loading }: Props) {
  const [value, setValue] = useState("");
  const [rpcUrl, setRpcUrl] = useState(RPC_PRESETS[0].url);
  const [customRpc, setCustomRpc] = useState("");
  const [simulate, setSimulate] = useState(true);
  const [showAdvanced, setShowAdvanced] = useState(false);

  const effectiveRpc = customRpc.trim() || rpcUrl;
  const canSubmit = value.trim().length > 10 && !loading;

  function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!canSubmit) return;
    onAnalyze(value.trim(), effectiveRpc, simulate);
  }

  return (
    <form onSubmit={handleSubmit} className="space-y-4">
      {/* Textarea */}
      <div className="relative">
        <textarea
          value={value}
          onChange={(e) => setValue(e.target.value)}
          placeholder="Paste base64-encoded Solana transaction here…"
          className={clsx(
            "w-full h-36 resize-none rounded-xl border font-mono text-xs p-4 pr-12",
            "bg-slate-50 dark:bg-slate-900 placeholder-slate-400",
            "focus:outline-none focus:ring-2 focus:ring-sky-400 dark:focus:ring-sky-600",
            "border-slate-200 dark:border-slate-700",
            "transition-colors"
          )}
          spellCheck={false}
          autoComplete="off"
        />
        {value && (
          <button
            type="button"
            onClick={() => setValue("")}
            className="absolute top-3 right-3 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 text-xs"
            aria-label="Clear"
          >
            ✕
          </button>
        )}
      </div>

      {/* Advanced toggle */}
      <button
        type="button"
        onClick={() => setShowAdvanced((v) => !v)}
        className="flex items-center gap-1 text-sm text-slate-500 hover:text-slate-800 dark:hover:text-slate-200 transition-colors"
      >
        {showAdvanced ? <ChevronUp className="w-4 h-4" /> : <ChevronDown className="w-4 h-4" />}
        Advanced options
      </button>

      {showAdvanced && (
        <div className="rounded-xl border border-slate-200 dark:border-slate-700 p-4 space-y-4 bg-slate-50 dark:bg-slate-900 animate-fade-in">
          {/* RPC preset */}
          <div className="space-y-1.5">
            <label className="text-xs font-medium text-slate-500 uppercase tracking-wide">
              Network
            </label>
            <div className="flex flex-wrap gap-2">
              {RPC_PRESETS.map(({ label, url }) => (
                <button
                  key={url}
                  type="button"
                  onClick={() => { setRpcUrl(url); setCustomRpc(""); }}
                  className={clsx(
                    "px-3 py-1.5 rounded-lg text-sm font-medium border transition-colors",
                    rpcUrl === url && !customRpc
                      ? "bg-sky-500 text-white border-sky-500"
                      : "border-slate-200 dark:border-slate-700 text-slate-600 dark:text-slate-300 hover:border-sky-400"
                  )}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>

          {/* Custom RPC */}
          <div className="space-y-1.5">
            <label className="text-xs font-medium text-slate-500 uppercase tracking-wide">
              Custom RPC URL
            </label>
            <input
              type="url"
              value={customRpc}
              onChange={(e) => setCustomRpc(e.target.value)}
              placeholder="https://your-rpc-endpoint.com"
              className={clsx(
                "w-full rounded-lg border px-3 py-2 text-sm",
                "bg-white dark:bg-slate-800 border-slate-200 dark:border-slate-700",
                "focus:outline-none focus:ring-2 focus:ring-sky-400",
                "placeholder-slate-400 font-mono"
              )}
            />
          </div>

          {/* Simulate toggle */}
          <label className="flex items-center gap-3 cursor-pointer select-none">
            <div
              onClick={() => setSimulate((v) => !v)}
              className={clsx(
                "relative w-10 h-5 rounded-full transition-colors",
                simulate ? "bg-sky-500" : "bg-slate-300 dark:bg-slate-600"
              )}
            >
              <span
                className={clsx(
                  "absolute top-0.5 left-0.5 w-4 h-4 rounded-full bg-white shadow transition-transform",
                  simulate ? "translate-x-5" : "translate-x-0"
                )}
              />
            </div>
            <span className="text-sm text-slate-600 dark:text-slate-300">
              Run simulation via RPC{" "}
              <span className="text-slate-400 text-xs">(adds ~1s)</span>
            </span>
          </label>
        </div>
      )}

      {/* Submit */}
      <button
        type="submit"
        disabled={!canSubmit}
        className={clsx(
          "w-full flex items-center justify-center gap-2 py-3 rounded-xl font-semibold text-sm transition-all",
          canSubmit
            ? "bg-sky-500 hover:bg-sky-600 text-white shadow-sm hover:shadow-md"
            : "bg-slate-200 dark:bg-slate-700 text-slate-400 cursor-not-allowed"
        )}
      >
        {loading ? (
          <>
            <Loader2 className="w-4 h-4 animate-spin" />
            Analyzing…
          </>
        ) : (
          <>
            <Search className="w-4 h-4" />
            Analyze Transaction
          </>
        )}
      </button>
    </form>
  );
}
