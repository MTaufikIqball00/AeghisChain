"use client";

import React, { useEffect, useState } from "react";
import Link from "next/link";
import { ArrowUpRight, RefreshCw } from "lucide-react";
import { apiFetch } from "@/lib/api";
import {
  Card,
  ErrorBanner,
  PageHeader,
  SeverityDistributionBar,
  SkeletonCard,
  StatusBadge,
} from "@/components/UiKit";

interface SystemHealth {
  service: string;
  version: string;
  timestamp: string;
  ports: { api: number; frontend: number; anvil: number };
  network: { name: string; chain_id: number; rpc_primary: string; rpc_fallback: string };
  counts: Record<string, number>;
  tools: Record<string, { available: boolean; version?: string | null; endpoint?: string }>;
  provenance: string;
}

interface FindingsSummary {
  total: number;
  by_severity: Record<string, number>;
  by_status: Record<string, number>;
}

export default function OverviewPage() {
  const [health, setHealth] = useState<SystemHealth | null>(null);
  const [summary, setSummary] = useState<FindingsSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    setError(null);
    try {
      const [h, s] = await Promise.all([
        apiFetch<SystemHealth>("/api/v1/system/health"),
        apiFetch<FindingsSummary>("/api/v1/findings/summary"),
      ]);
      setHealth(h);
      setSummary(s);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to reach Rust API");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  const kpis = [
    { label: "Projects", key: "projects", href: "/projects" },
    { label: "Contracts", key: "contracts", href: "/audit" },
    { label: "Security Findings", key: "findings", href: "/findings" },
    { label: "Simulations", key: "simulation_runs", href: "/simulations" },
    { label: "Observed Txs", key: "transaction_events", href: "/monitor" },
    { label: "Open Incidents", key: "incidents", href: "/incidents" },
  ];

  const quickActions = [
    { label: "New Contract Audit", href: "/audit", desc: "Solidity & Rust static + semantic scan" },
    { label: "Poll Sepolia Block", href: "/monitor", desc: "Live free RPC block & eth_call simulator" },
    { label: "Inspect Proxy & Oracle", href: "/proxies-oracles", desc: "EIP-1967 slots & Chainlink freshness" },
    { label: "Explore Forensics Graph", href: "/forensics", desc: "Interactive observed wallet graph" },
  ];

  return (
    <div>
      <PageHeader
        title="Security Operations Overview"
        subtitle="Real-time metrics sourced exclusively from the AEGISCHAIN Rust API and SQLite store."
        provenance={health ? `LIVE · ${new Date(health.timestamp).toLocaleTimeString()}` : "CONNECTING"}
        action={
          <button
            type="button"
            onClick={load}
            disabled={loading}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs rounded border border-[#232b3a] bg-[#171d28] hover:bg-[#1e2636] transition-colors disabled:opacity-60"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${loading ? "animate-spin" : ""}`} />
            Refresh
          </button>
        }
      />

      {error && <ErrorBanner message={error} />}

      {loading && !health ? (
        <div className="space-y-4">
          <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-3">
            {kpis.map((k) => (
              <SkeletonCard key={k.key} lines={1} />
            ))}
          </div>
          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <SkeletonCard lines={4} />
            <SkeletonCard lines={4} />
          </div>
        </div>
      ) : health ? (
        <>
          <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-3 mb-5">
            {kpis.map((k) => (
              <Link
                key={k.key}
                href={k.href}
                className="surface-card surface-card-interactive rounded-lg p-4 block group"
              >
                <div className="flex items-center justify-between text-[11px] text-[#93a0b4]">
                  <span>{k.label}</span>
                  <ArrowUpRight className="w-3 h-3 opacity-0 group-hover:opacity-100 text-sky-400 transition-opacity" />
                </div>
                <div className="text-2xl font-mono font-semibold text-[#e6ebf2] mt-1">
                  {health.counts[k.key] ?? 0}
                </div>
              </Link>
            ))}
          </div>

          {summary && (
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-5">
              <Card
                title={`Severity Distribution (${summary.total} Total)`}
                action={
                  <Link href="/findings" className="text-[11px] text-sky-400 hover:underline">
                    Triage Findings →
                  </Link>
                }
              >
                <SeverityDistributionBar counts={summary.by_severity} />
              </Card>

              <Card title="Verification Lifecycle Breakdown">
                <div className="flex flex-wrap gap-2">
                  {Object.entries(summary.by_status).map(([st, cnt]) => (
                    <div
                      key={st}
                      className="px-2.5 py-1.5 rounded border border-[#232b3a] bg-[#0d1017] text-[11px] font-mono flex items-center gap-2"
                    >
                      <span className="text-[#93a0b4]">{st}</span>
                      <span className="text-[#e6ebf2] font-semibold">{cnt}</span>
                    </div>
                  ))}
                </div>
              </Card>
            </div>
          )}

          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3 mb-5">
            {quickActions.map((qa) => (
              <Link
                key={qa.href}
                href={qa.href}
                className="surface-card surface-card-interactive rounded-lg p-3.5 block"
              >
                <div className="text-xs font-semibold text-sky-300 flex items-center justify-between">
                  <span>{qa.label}</span>
                  <ArrowUpRight className="w-3.5 h-3.5" />
                </div>
                <p className="text-[11px] text-[#93a0b4] mt-1">{qa.desc}</p>
              </Link>
            ))}
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <Card title="Active EVM Network & Ports">
              <dl className="space-y-2 text-xs">
                <div className="flex justify-between gap-2">
                  <dt className="text-[#93a0b4]">Network</dt>
                  <dd className="font-mono">{health.network.name} (Chain {health.network.chain_id})</dd>
                </div>
                <div className="flex justify-between gap-2">
                  <dt className="text-[#93a0b4]">Primary Free RPC</dt>
                  <dd className="font-mono text-sky-300 truncate max-w-[260px]">{health.network.rpc_primary}</dd>
                </div>
                <div className="flex justify-between gap-2">
                  <dt className="text-[#93a0b4]">Fallback Free RPC</dt>
                  <dd className="font-mono text-[#93a0b4] truncate max-w-[260px]">{health.network.rpc_fallback}</dd>
                </div>
                <div className="flex justify-between gap-2">
                  <dt className="text-[#93a0b4]">Ports (API / UI / Anvil)</dt>
                  <dd className="font-mono">
                    {health.ports.api} / {health.ports.frontend} / {health.ports.anvil}
                  </dd>
                </div>
              </dl>
            </Card>

            <Card title="Verified Local Tooling Status">
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 text-xs">
                {Object.entries(health.tools).map(([name, info]) => (
                  <div
                    key={name}
                    className="flex items-center justify-between px-2.5 py-1.5 rounded bg-[#0d1017] border border-[#232b3a]"
                  >
                    <span className="font-mono text-[#e6ebf2] truncate">{name}</span>
                    <StatusBadge status={info.available ? "HEALTHY" : "UNAVAILABLE"} />
                  </div>
                ))}
              </div>
            </Card>
          </div>
        </>
      ) : null}
    </div>
  );
}
