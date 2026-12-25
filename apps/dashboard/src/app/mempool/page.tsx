"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader } from "@/components/UiKit";

interface TxEvent {
  id: string;
  tx_hash: string;
  from_address: string;
  to_address?: string | null;
  value_wei: string;
  risk_score: number;
  risk_reasons: string;
  provenance: string;
}

export default function MempoolPage() {
  const [txs, setTxs] = useState<TxEvent[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await apiFetch<{ items: TxEvent[] }>(
        "/api/v1/transactions?scope=SHARED_NODE_PENDING_MEMPOOL&limit=40"
      );
      setTxs(res.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load pending txs");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function pollPending() {
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/monitoring/poll-mempool", { method: "POST" });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Pending mempool poll failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Mempool Monitor (Shared-Node Visibility)"
        subtitle="Best-effort pending transaction feed from free public RPCs. Private MEV/builder orderflow is NOT visible."
        provenance="SHARED_NODE_PENDING_MEMPOOL"
        action={
          <button
            type="button"
            disabled={busy}
            onClick={pollPending}
            className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            {busy ? "Polling..." : "Poll Pending Block"}
          </button>
        }
      />
      {error && <ErrorBanner message={error} />}

      <Card title={`Observed Pending Transactions (${txs.length})`}>
        {txs.length === 0 ? (
          <EmptyState
            title="No pending transactions recorded"
            description="Click Poll Pending Block (requires sign-in) to sample currently visible pending transactions from the connected Sepolia RPC."
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs font-mono">
              <thead className="border-b border-[#232b3a] text-[#93a0b4]">
                <tr>
                  <th className="py-2 pr-3">Tx Hash</th>
                  <th className="py-2 pr-3">From → To</th>
                  <th className="py-2 pr-3">Risk Score</th>
                  <th className="py-2">Signals</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232b3a]">
                {txs.map((t) => (
                  <tr key={t.id}>
                    <td className="py-2 pr-3 text-sky-300">{t.tx_hash.slice(0, 14)}...</td>
                    <td className="py-2 pr-3">
                      {t.from_address.slice(0, 8)} → {t.to_address ? t.to_address.slice(0, 8) : "DEPLOY"}
                    </td>
                    <td className="py-2 pr-3">{t.risk_score}</td>
                    <td className="py-2 text-[11px] text-[#93a0b4]">{t.risk_reasons}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>
    </div>
  );
}
