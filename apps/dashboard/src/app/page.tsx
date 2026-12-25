"use client";

import React, { useEffect, useState } from "react";
import Link from "next/link";
import { apiFetch } from "@/lib/api";
import { Card, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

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

export default function OverviewPage() {
  const [health, setHealth] = useState<SystemHealth | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  async function load() {
    setLoading(true);
    setError(null);
    try {
      const data = await apiFetch<SystemHealth>("/api/v1/system/health");
      setHealth(data);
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
            className="px-3 py-1.5 text-xs rounded border border-[#232b3a] bg-[#171d28] hover:bg-[#1e2636]"
          >
            Refresh
          </button>
        }
      />

      {error && <ErrorBanner message={error} />}

      {loading && !health ? (
        <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-3">
          {kpis.map((k) => (
            <div key={k.key} className="h-20 rounded-lg border border-[#232b3a] bg-[#11151d] animate-pulse" />
          ))}
        </div>
      ) : health ? (
        <>
          <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-3 mb-6">
            {kpis.map((k) => (
              <Link
                key={k.key}
                href={k.href}
                className="rounded-lg border border-[#232b3a] bg-[#11151d] hover:border-sky-500/40 p-4 transition-colors"
              >
                <div className="text-[11px] text-[#93a0b4]">{k.label}</div>
                <div className="text-2xl font-mono font-semibold text-[#e6ebf2] mt-1">
                  {health.counts[k.key] ?? 0}
                </div>
              </Link>
            ))}
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
            <Card title="Active EVM Network & Ports">
              <dl className="space-y-2 text-xs">
                <div className="flex justify-between">
                  <dt className="text-[#93a0b4]">Network</dt>
                  <dd className="font-mono">{health.network.name} (Chain {health.network.chain_id})</dd>
                </div>
                <div className="flex justify-between">
                  <dt className="text-[#93a0b4]">Primary Free RPC</dt>
                  <dd className="font-mono text-sky-300 truncate max-w-[260px]">{health.network.rpc_primary}</dd>
                </div>
                <div className="flex justify-between">
                  <dt className="text-[#93a0b4]">Fallback Free RPC</dt>
                  <dd className="font-mono text-[#93a0b4] truncate max-w-[260px]">{health.network.rpc_fallback}</dd>
                </div>
                <div className="flex justify-between">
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
