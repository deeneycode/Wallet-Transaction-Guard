import type { Metadata } from "next";
import "./globals.css";
import { Providers } from "./providers";
import { Navbar } from "@/components/Navbar";

export const metadata: Metadata = {
  title: "Wallet Transaction Guard",
  description: "Decode and risk-analyze Solana transactions before you sign.",
  openGraph: {
    title: "Wallet Transaction Guard",
    description: "Decode and risk-analyze Solana transactions before you sign.",
    type: "website",
  },
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body className="min-h-screen bg-slate-50 dark:bg-slate-900 text-slate-900 dark:text-slate-100 antialiased">
        <Providers>
          <Navbar />
          <main className="mx-auto max-w-5xl px-4 py-10">{children}</main>
          <footer className="mt-20 border-t border-slate-200 dark:border-slate-800 py-6 text-center text-sm text-slate-400">
            Wallet Transaction Guard — not financial advice. Always verify.
          </footer>
        </Providers>
      </body>
    </html>
  );
}
