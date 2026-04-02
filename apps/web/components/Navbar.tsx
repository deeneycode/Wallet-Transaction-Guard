"use client";

import Link from "next/link";
import { ShieldCheck } from "lucide-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 border-b border-slate-200 dark:border-slate-800 bg-white/90 dark:bg-slate-900/90 backdrop-blur">
      <div className="mx-auto max-w-5xl px-4 h-14 flex items-center justify-between">
        <Link
          href="/"
          className="flex items-center gap-2 font-semibold hover:opacity-80 transition-opacity"
        >
          <div className="w-7 h-7 rounded-lg bg-sky-500 flex items-center justify-center">
            <ShieldCheck className="w-4 h-4 text-white" />
          </div>
          <span className="text-sm">TxGuard</span>
        </Link>

        <nav className="flex items-center gap-4">
          <a
            href="https://github.com"
            target="_blank"
            rel="noopener noreferrer"
            className="text-sm text-slate-500 hover:text-slate-900 dark:hover:text-slate-100 transition-colors hidden sm:block"
          >
            GitHub
          </a>
          {/* Wallet adapter button — renders null on SSR, hydrates on client */}
          <WalletMultiButton />
        </nav>
      </div>
    </header>
  );
}
