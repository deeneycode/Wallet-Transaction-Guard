"use client";

import { useState } from "react";
import clsx from "clsx";
import { ChevronDown, ChevronUp, Code, Zap } from "lucide-react";
import type { ParsedInstruction } from "@/lib/types";
import { actionSummary } from "@/lib/types";

const PROGRAM_COLORS: Record<string, { bg: string; text: string; dot: string }> = {
  "System Program":            { bg: "bg-purple-50 dark:bg-purple-950/30",  text: "text-purple-700 dark:text-purple-400",  dot: "bg-purple-500" },
  "SPL Token":                 { bg: "bg-blue-50 dark:bg-blue-950/30",    text: "text-blue-700 dark:text-blue-400",    dot: "bg-blue-500" },
  "Token-2022":                { bg: "bg-blue-50 dark:bg-blue-950/30",    text: "text-blue-700 dark:text-blue-400",    dot: "bg-blue-500" },
  "Associated Token Account":  { bg: "bg-teal-50 dark:bg-teal-950/30",    text: "text-teal-700 dark:text-teal-400",    dot: "bg-teal-500" },
  "Compute Budget":            { bg: "bg-slate-100 dark:bg-slate-800",    text: "text-slate-600 dark:text-slate-400",  dot: "bg-slate-400" },
};

function programStyle(name: string) {
  return (
    PROGRAM_COLORS[name] ?? {
      bg: "bg-amber-50 dark:bg-amber-950/30",
      text: "text-amber-700 dark:text-amber-400",
      dot: "bg-amber-500",
    }
  );
}

interface InstructionCardProps {
  ix: ParsedInstruction;
  index: number;
}

function InstructionCard({ ix, index }: InstructionCardProps) {
  const [open, setOpen] = useState(false);
  const style = programStyle(ix.program_name);

  return (
    <div className="border border-slate-200 dark:border-slate-700 rounded-xl overflow-hidden bg-white dark:bg-slate-800">
      {/* Header row — always visible */}
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="w-full flex items-center gap-3 px-4 py-3.5 hover:bg-slate-50 dark:hover:bg-slate-700/50 transition-colors text-left"
      >
        {/* Index badge */}
        <span className="w-6 h-6 rounded-full bg-slate-100 dark:bg-slate-700 flex items-center justify-center text-xs font-mono font-semibold text-slate-500 shrink-0">
          {index}
        </span>

        {/* Program badge */}
        <span className={clsx("flex items-center gap-1.5 text-xs font-semibold px-2.5 py-1 rounded-full", style.bg, style.text)}>
          <span className={clsx("w-1.5 h-1.5 rounded-full", style.dot)} />
          {ix.program_name}
        </span>

        {/* Summary */}
        <span className="flex-1 text-sm text-slate-700 dark:text-slate-300 truncate">
          {ix.decoded ? actionSummary(ix.decoded) : <span className="italic text-slate-400">No decoder</span>}
        </span>

        {/* Expand icon */}
        {open ? (
          <ChevronUp className="w-4 h-4 text-slate-400 shrink-0" />
        ) : (
          <ChevronDown className="w-4 h-4 text-slate-400 shrink-0" />
        )}
      </button>

      {/* Expanded detail */}
      {open && (
        <div className="border-t border-slate-100 dark:border-slate-700 px-4 py-4 space-y-4 bg-slate-50 dark:bg-slate-900/50 animate-fade-in">
          {/* Program ID */}
          <div className="space-y-1">
            <p className="text-xs font-medium text-slate-400 uppercase tracking-wide">Program</p>
            <p className="font-mono text-xs text-slate-600 dark:text-slate-300 break-all">
              {ix.program_id}
            </p>
          </div>

          {/* Accounts */}
          {ix.accounts.length > 0 && (
            <div className="space-y-1">
              <p className="text-xs font-medium text-slate-400 uppercase tracking-wide">
                Accounts ({ix.accounts.length})
              </p>
              <ul className="space-y-1">
                {ix.accounts.map((acc, i) => (
                  <li key={i} className="flex items-center gap-2 font-mono text-xs">
                    <span className="text-slate-400 w-4 text-right shrink-0">{i}</span>
                    <a
                      href={`https://explorer.solana.com/address/${acc}`}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-slate-600 dark:text-slate-300 hover:text-sky-500 transition-colors break-all"
                    >
                      {acc}
                    </a>
                  </li>
                ))}
              </ul>
            </div>
          )}

          {/* Raw data */}
          <div className="space-y-1">
            <p className="text-xs font-medium text-slate-400 uppercase tracking-wide flex items-center gap-1">
              <Code className="w-3.5 h-3.5" />
              Raw data (base64)
            </p>
            <p className="font-mono text-xs text-slate-500 break-all bg-white dark:bg-slate-800 rounded-lg px-3 py-2 border border-slate-200 dark:border-slate-700">
              {ix.data_base64 || <span className="italic">empty</span>}
            </p>
          </div>
        </div>
      )}
    </div>
  );
}

interface Props {
  instructions: ParsedInstruction[];
}

export function InstructionList({ instructions }: Props) {
  return (
    <section className="space-y-3">
      <h2 className="font-semibold flex items-center gap-2">
        <Zap className="w-4 h-4 text-sky-500" />
        Instructions ({instructions.length})
      </h2>
      <div className="space-y-2">
        {instructions.map((ix, i) => (
          <InstructionCard key={i} ix={ix} index={i} />
        ))}
      </div>
    </section>
  );
}
