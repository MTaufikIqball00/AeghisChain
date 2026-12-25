"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface ProxyObs {
  id: string;
  address: string;
  network: string;
  proxy_pattern: string;
  implementation_address?: string | null;
  admin_address?: string | null;
  risk_notes: string;
  provenance: string;
}
interface OracleObs {
  id: string;
  feed_name: string;
  feed_address: string;
  latest_answer?: string | null;
  decimals?: number | null;
  staleness_seconds?: number | null;
  status: string;
  risk_notes: string;
  provenance: string;
}

export default function ProxiesOraclesPage() {
  const [proxies, setProxies] = useState<ProxyObs[]>([]);
  const [oracles, setOracles] = useState<OracleObs[]>([]);
  const [proxyAddr, setProxyAddr] = useState("");
  const [feedName, setFeedName] = useState("ETH / USD (Sepolia Chainlink)");
  // Verified Chainlink ETH/USD AggregatorV3 on Ethereum Sepolia
  const [feedAddr, setFeedAddr] = useState("0x694AA1769357215DE4FAC081bf1f309aDC325306");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const [p, o] = await Promise.all([
        apiFetch<{ items: ProxyObs[] }>("/api/v1/proxies"),
        apiFetch<{ items: OracleObs[] }>("/api/v1/oracles"),
      ]);
      setProxies(p.items);
      setOracles(o.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load observations");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function inspectProxy(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/proxies/inspect", {
        method: "POST",
        body: JSON.stringify({ address: proxyAddr }),
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Proxy inspection failed");
    } finally {
      setBusy(false);
    }
  }

  async function inspectOracle(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/oracles/inspect", {
        method: "POST",
        body: JSON.stringify({
          feed_name: feedName,
          feed_address: feedAddr,
          max_staleness_secs: 3600,
        }),
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Oracle inspection failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Proxy & Oracle Security Monitor"
        subtitle="Live EIP-1967 storage-slot inspection and Chainlink AggregatorV3 freshness verification on Ethereum Sepolia."
        provenance="LIVE SEPOLIA RPC"
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card title="EIP-1967 Proxy Inspector">
          <form onSubmit={inspectProxy} className="flex gap-2 mb-4">
            <input
              required
              value={proxyAddr}
              onChange={(e) => setProxyAddr(e.target.value)}
              placeholder="0x... Sepolia contract address"
              className="flex-1 px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
            />
            <button
              type="submit"
              disabled={busy}
              className="px-3 py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400"
            >
              Inspect Slots
            </button>
          </form>
          {proxies.length === 0 ? (
            <EmptyState title="No proxy observations" description="Enter a deployed EVM address to read EIP-1967 implementation & admin slots." />
          ) : (
            <div className="space-y-2">
              {proxies.map((p) => (
                <div key={p.id} className="p-3 rounded border border-[#232b3a] bg-[#0d1017] text-xs">
                  <div className="flex items-center justify-between gap-2 mb-1">
                    <span className="font-mono text-[#e6ebf2] truncate">{p.address}</span>
                    <StatusBadge status={p.proxy_pattern} />
                  </div>
                  <div className="font-mono text-[11px] text-[#93a0b4]">
                    Impl: {p.implementation_address || "None"} · Admin: {p.admin_address || "None"}
                  </div>
                  <p className="text-[#93a0b4] mt-1">{p.risk_notes}</p>
                </div>
              ))}
            </div>
          )}
        </Card>

        <Card title="Chainlink Oracle Freshness Inspector">
          <form onSubmit={inspectOracle} className="space-y-2 mb-4">
            <input
              required
              value={feedName}
              onChange={(e) => setFeedName(e.target.value)}
              className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
            />
            <div className="flex gap-2">
              <input
                required
                value={feedAddr}
                onChange={(e) => setFeedAddr(e.target.value)}
                className="flex-1 px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
              />
              <button
                type="submit"
                disabled={busy}
                className="px-3 py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400"
              >
                Query Feed
              </button>
            </div>
          </form>
          {oracles.length === 0 ? (
            <EmptyState title="No oracle checks yet" description="Query a Chainlink AggregatorV3 feed address to verify live decimals and staleness." />
          ) : (
            <div className="space-y-2">
              {oracles.map((o) => (
                <div key={o.id} className="p-3 rounded border border-[#232b3a] bg-[#0d1017] text-xs">
                  <div className="flex items-center justify-between gap-2 mb-1">
                    <span className="font-medium text-[#e6ebf2]">{o.feed_name}</span>
                    <StatusBadge status={o.status} />
                  </div>
                  <div className="font-mono text-[11px] text-sky-300">
                    raw={o.latest_answer ?? "n/a"} · dec={o.decimals ?? "n/a"} · stale={o.staleness_seconds ?? "n/a"}s
                  </div>
                  <p className="text-[#93a0b4] mt-1">{o.risk_notes}</p>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>
    </div>
  );
}
