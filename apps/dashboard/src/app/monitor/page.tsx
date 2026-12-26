"use client";

import React, { useEffect, useState } from "react";
import { Trash2 } from "lucide-react";
import { apiFetch } from "@/lib/api";
import {
  Card,
  CopyButton,
  EmptyState,
  ErrorBanner,
  PageHeader,
  StatusBadge,
} from "@/components/UiKit";
import { useToast } from "@/components/ToastProvider";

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
interface TxSimResult {
  network: string;
  rpc_used: string;
  to: string;
  decoded_selector?: string | null;
  success: boolean;
  return_data_or_error: string;
  estimated_gas?: number | null;
  provenance: string;
  limitation_note: string;
}

export default function MonitorPage() {
  const { toast } = useToast();
  const [watched, setWatched] = useState<MonitoredAddr[]>([]);
  const [txs, setTxs] = useState<TxEvent[]>([]);
  const [label, setLabel] = useState("");
  const [address, setAddress] = useState("");
  const [lastBlock, setLastBlock] = useState<number | null>(null);
  const [onlyRisky, setOnlyRisky] = useState(false);

  // Live eth_call Simulator state
  const [simTo, setSimTo] = useState("0x694AA1769357215DE4FAC081bf1f309aDC325306");
  const [simData, setSimData] = useState("0x313ce567");
  const [simResult, setSimResult] = useState<TxSimResult | null>(null);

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
      toast({ title: "Address added to watchlist", variant: "success" });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to add watched address");
    }
  }

  async function removeWatch(id: string) {
    setError(null);
    try {
      await apiFetch(`/api/v1/monitoring/addresses/${id}`, { method: "DELETE" });
      toast({ title: "Removed from watchlist", variant: "info" });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to remove address");
    }
  }

  async function pollLiveBlock() {
    setError(null);
    setBusy(true);
    try {
      const res = await apiFetch<{ snapshot: { block_number: number; transactions: TxEvent[] } }>(
        "/api/v1/monitoring/poll-block",
        { method: "POST" }
      );
      setLastBlock(res.snapshot.block_number);
      toast({
        title: `Polled Sepolia Block #${res.snapshot.block_number}`,
        description: `${res.snapshot.transactions.length} transactions scored`,
        variant: "success",
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "RPC poll failed");
    } finally {
      setBusy(false);
    }
  }

  async function runEthCallSim(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      const res = await apiFetch<{ simulation: TxSimResult }>("/api/v1/monitoring/simulate-tx", {
        method: "POST",
        body: JSON.stringify({ to: simTo, data: simData }),
      });
      setSimResult(res.simulation);
      toast({
        title: res.simulation.success ? "eth_call succeeded" : "eth_call reverted/failed",
        variant: res.simulation.success ? "success" : "error",
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Transaction simulation failed");
    } finally {
      setBusy(false);
    }
  }

  const displayedTxs = onlyRisky ? txs.filter((t) => t.risk_score > 0) : txs;

  return (
    <div>
      <PageHeader
        title="Live Blockchain Monitor"
        subtitle="Poll live confirmed blocks on Ethereum Sepolia (PublicNode primary / dRPC fallback), risk-score transactions, and run read-only eth_call simulations."
        provenance={lastBlock ? `LIVE BLOCK #${lastBlock}` : "SEPOLIA FREE RPC"}
        action={
          <button
            type="button"
            disabled={busy}
            onClick={pollLiveBlock}
            className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50 transition-colors"
          >
            {busy ? "Polling Sepolia..." : "Poll Latest Block"}
          </button>
        }
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-4">
        <Card title="Watchlist Addresses">
          <form onSubmit={addWatch} className="grid grid-cols-1 sm:grid-cols-3 gap-2 mb-3">
            <input
              required
              value={label}
              onChange={(e) => setLabel(e.target.value)}
              placeholder="Label (e.g. Treasury)"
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
              className="px-3 py-2 text-xs font-medium rounded bg-[#171d28] border border-[#232b3a] hover:bg-[#1e2636] transition-colors"
            >
              Add Watch
            </button>
          </form>
          <div className="flex flex-wrap gap-2">
            {watched.length === 0 ? (
              <span className="text-xs text-[#93a0b4]">No watched addresses yet.</span>
            ) : (
              watched.map((w) => (
                <span
                  key={w.id}
                  className="inline-flex items-center gap-2 px-2.5 py-1 text-[11px] font-mono rounded bg-[#0d1017] border border-[#232b3a]"
                >
                  <span>
                    {w.label}: {w.address.slice(0, 10)}...
                  </span>
                  <button
                    type="button"
                    aria-label={`Remove ${w.label}`}
                    onClick={() => removeWatch(w.id)}
                    className="text-[#93a0b4] hover:text-red-400 transition-colors"
                  >
                    <Trash2 className="w-3 h-3" />
                  </button>
                </span>
              ))
            )}
          </div>
        </Card>

        <Card title="Live Sepolia eth_call Simulator (Read-Only)">
          <form onSubmit={runEthCallSim} className="space-y-2">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <input
                required
                value={simTo}
                onChange={(e) => setSimTo(e.target.value)}
                placeholder="Target 0x address"
                className="px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
              />
              <input
                value={simData}
                onChange={(e) => setSimData(e.target.value)}
                placeholder="0x calldata (e.g. 0x313ce567)"
                className="px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <div className="flex items-center justify-between gap-2">
              <span className="text-[10px] font-mono text-[#93a0b4]">
                Preset: Chainlink Sepolia ETH/USD `decimals()`
              </span>
              <button
                type="submit"
                disabled={busy}
                className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500/15 text-sky-300 border border-sky-500/40 hover:bg-sky-500/25 transition-colors"
              >
                Simulate eth_call
              </button>
            </div>
          </form>
          {simResult && (
            <div className="mt-3 p-2.5 rounded border border-[#232b3a] bg-[#090b0f] text-[11px] font-mono space-y-1">
              <div className="flex items-center justify-between">
                <StatusBadge status={simResult.success ? "COMPLETED" : "ERROR"} />
                <span className="text-[#93a0b4]">
                  gas: {simResult.estimated_gas ?? "n/a"} · {simResult.decoded_selector || "custom selector"}
                </span>
              </div>
              <div className="text-sky-300 break-all">result: {simResult.return_data_or_error}</div>
              <div className="text-[10px] text-[#93a0b4]">{simResult.limitation_note}</div>
            </div>
          )}
        </Card>
      </div>

      <Card
        title={`Observed Confirmed Transactions (${displayedTxs.length})`}
        action={
          <label className="inline-flex items-center gap-1.5 text-xs text-[#93a0b4]">
            <input
              type="checkbox"
              checked={onlyRisky}
              onChange={(e) => setOnlyRisky(e.target.checked)}
            />
            Risk &gt; 0 only
          </label>
        }
      >
        {displayedTxs.length === 0 ? (
          <EmptyState
            title="No matching transactions"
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
                {displayedTxs.map((t) => (
                  <tr key={t.id} className="hover:bg-[#141a24] transition-colors">
                    <td className="py-2 pr-3 text-[#93a0b4]">{t.block_number ?? "-"}</td>
                    <td className="py-2 pr-3 text-sky-300">
                      <div className="inline-flex items-center gap-1.5">
                        <span>{t.tx_hash.slice(0, 14)}...</span>
                        <CopyButton text={t.tx_hash} label="" />
                      </div>
                    </td>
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
