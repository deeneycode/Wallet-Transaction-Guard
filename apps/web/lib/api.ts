// lib/api.ts
// Thin fetch wrapper for the txguard-api backend.

import type { AnalysisResult, AnalyzeRequest, ApiError, SimulationResult } from "./types";

const API_BASE =
  process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:3001";

async function post<T>(path: string, body: unknown): Promise<T> {
  const res = await fetch(`${API_BASE}${path}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });

  if (!res.ok) {
    let errorPayload: ApiError | null = null;
    try {
      errorPayload = await res.json();
    } catch {
      // body wasn't JSON
    }
    throw new Error(
      errorPayload?.error?.message ?? `HTTP ${res.status}: ${res.statusText}`
    );
  }

  return res.json() as Promise<T>;
}

/** Full analyze pipeline: parse + decode + simulate + risk report */
export async function analyzeTransaction(
  req: AnalyzeRequest
): Promise<AnalysisResult> {
  return post<AnalysisResult>("/analyze", req);
}

/** Standalone simulation — returns raw simulation result */
export async function simulateTransaction(
  transaction: string,
  rpc_url?: string
): Promise<SimulationResult> {
  return post<SimulationResult>("/simulate", { transaction, rpc_url });
}

/** Health check */
export async function checkHealth(): Promise<{ status: string; version: string }> {
  const res = await fetch(`${API_BASE}/health`);
  return res.json();
}
