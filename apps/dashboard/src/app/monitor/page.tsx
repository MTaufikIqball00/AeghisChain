"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface MonitoredAddr { id: string; label: string; address: string; network: string; }
interface TxEvent {
  id: string;
  tx_hash: string;
  block_number?: number | null;
  from_address: string;
  to_address?: string | null;
  value_wei: string;
  risk_score: number;
  risk_reasons: string;
  provenance: string;
}

export default function MonitorPage() {
  const [watched, setWatched] = useState<MonitoredAddr[]>([]);
  const [txs, setTxs] = useState<TxEvent[]>([]);
  const [label, setLabel] = useState("");
  const [address, setAddress] = useState("");
  const [lastBlock, setLastBlock] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const [w, t] = await Promise.all([
        apiFetch<{ items: MonitoredAddr[] }>("/api/v1/monitoring/addresses"),
        apiFetch<{ items: TxEvent[] }>("/api/v1/transactions?scope=CONFIRMED_PUBLIC_BLOCK&limit=40"),
      ]);
      setWatched(w.items);
      setTxs(t.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load monitor state");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function addWatch(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      await apiFetch("/api/v1/monitoring/addresses", {
        method: "POST",
        body: JSON.stringify({ label, address }),
      });
      setLabel("");
      setAddress("");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add watched address");
    }
  }

  async function pollLiveBlock() {
    setError(null);
    setBusy(true);
    try {
      const res = await apiFetch<{ snapshot: { block_number: number } }>("/api/v1/monitoring/poll-block", {
        method: "POST",
      });
      setLastBlock(res.snapshot.block_number);
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "RPC poll failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Live Blockchain Monitor"
        subtitle="Poll live confirmed blocks on Ethereum Sepolia (PublicNode primary / dRPC fallback) with deterministic transaction risk scoring."
        provenance={lastBlock ? `LIVE BLOCK #${lastBlock}` : "SEPOLIA FREE RPC"}
        action={
          <button
            type="button"
            disabled={busy}
            onClick={pollLiveBlock}
            className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            {busy ? "Polling Sepolia..." : "Poll Latest Block"}
          </button>
        }
      />
      {error && <ErrorBanner message={error} />}

      <Card title="Watchlist Addresses" className="mb-4">
        <form onSubmit={addWatch} className="grid grid-cols-1 md:grid-cols-3 gap-2 mb-3">
          <input
            required
            value={label}
            onChange={(e) => setLabel(e.target.value)}
            placeholder="Label (e.g. Treasury Proxy)"
            className="px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
          />
          <input
            required
            value={address}
            onChange={(e) => setAddress(e.target.value)}
            placeholder="0x..."
            className="px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
          />
          <button
            type="submit"
            className="px-3 py-2 text-xs font-medium rounded bg-[#171d28] border border-[#232b3a] hover:bg-[#1e2636]"
          >
            Add to Watchlist
          </button>
        </form>
        <div className="flex flex-wrap gap-2">
          {watched.map((w) => (
            <span key={w.id} className="px-2.5 py-1 text-[11px] font-mono rounded bg-[#0d1017] border border-[#232b3a]">
              {w.label}: {w.address.slice(0, 10)}...
            </span>
          ))}
        </div>
      </Card>

      <Card title={`Observed Confirmed Transactions (${txs.length})`}>
        {txs.length === 0 ? (
          <EmptyState
            title="No live transactions ingested yet"
            description="Sign in and click Poll Latest Block to fetch and risk-score live Ethereum Sepolia transactions."
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs font-mono">
              <thead className="border-b border-[#232b3a] text-[#93a0b4]">
                <tr>
                  <th className="py-2 pr-3">Block</th>
                  <th className="py-2 pr-3">Tx Hash</th>
                  <th className="py-2 pr-3">From → To</th>
                  <th className="py-2 pr-3">Risk</th>
                  <th className="py-2">Signals</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232b3a]">
                {txs.map((t) => (
                  <tr key={t.id}>
                    <td className="py-2 pr-3 text-[#93a0b4]">{t.block_number ?? "-"}</td>
                    <td className="py-2 pr-3 text-sky-300">{t.tx_hash.slice(0, 14)}...</td>
                    <td className="py-2 pr-3 text-[#e6ebf2]">
                      {t.from_address.slice(0, 8)} → {t.to_address ? t.to_address.slice(0, 8) : "DEPLOY"}
                    </td>
                    <td className="py-2 pr-3">
                      <StatusBadge status={t.risk_score >= 30 ? `RISK_${t.risk_score}` : `LOW_${t.risk_score}`} />
                    </td>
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
