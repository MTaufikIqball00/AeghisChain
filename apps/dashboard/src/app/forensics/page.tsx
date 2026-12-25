"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface ForensicRel {
  id: string;
  source_address: string;
  target_address: string;
  relation_type: string;
  confidence_label: string;
  evidence: string;
  provenance: string;
}

export default function ForensicsPage() {
  const [rels, setRels] = useState<ForensicRel[]>([]);
  const [hubs, setHubs] = useState<{ address: string; degree: number }[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    try {
      const res = await apiFetch<{
        items: ForensicRel[];
        cluster_summary: { top_connected_addresses: { address: string; degree: number }[] };
      }>("/api/v1/forensics/relationships");
      setRels(res.items);
      setHubs(res.cluster_summary?.top_connected_addresses || []);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load forensics graph");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function derive() {
    setError(null);
    try {
      await apiFetch("/api/v1/forensics/derive", { method: "POST" });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to derive relationships");
    }
  }

  return (
    <div>
      <PageHeader
        title="On-Chain Forensics & Wallet Graph"
        subtitle="Observed wallet and contract relationships stored in SQLite with explicit evidence and provenance. Proximity does not imply malicious intent."
        action={
          <button
            type="button"
            onClick={derive}
            className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400"
          >
            Derive From Observed Txs
          </button>
        }
      />
      {error && <ErrorBanner message={error} />}

      {hubs.length > 0 && (
        <Card title="Top Connected Addresses (Observed Degree)" className="mb-4">
          <div className="flex flex-wrap gap-2">
            {hubs.map((h) => (
              <div key={h.address} className="px-2.5 py-1.5 rounded bg-[#0d1017] border border-[#232b3a] text-xs font-mono">
                {h.address.slice(0, 12)}... <span className="text-sky-400">({h.degree})</span>
              </div>
            ))}
          </div>
        </Card>
      )}

      <Card title={`Observed Relationship Edges (${rels.length})`}>
        {rels.length === 0 ? (
          <EmptyState
            title="No forensic edges derived yet"
            description="Poll live blocks in Live Blockchain Monitor, then click Derive From Observed Txs."
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs font-mono">
              <thead className="border-b border-[#232b3a] text-[#93a0b4]">
                <tr>
                  <th className="py-2 pr-3">Source → Target</th>
                  <th className="py-2 pr-3">Relation</th>
                  <th className="py-2 pr-3">Label</th>
                  <th className="py-2">Evidence</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232b3a]">
                {rels.map((r) => (
                  <tr key={r.id}>
                    <td className="py-2 pr-3 text-[#e6ebf2]">
                      {r.source_address.slice(0, 10)} → {r.target_address.slice(0, 10)}
                    </td>
                    <td className="py-2 pr-3 text-sky-300">{r.relation_type}</td>
                    <td className="py-2 pr-3"><StatusBadge status={r.confidence_label} /></td>
                    <td className="py-2 text-[11px] text-[#93a0b4]">{r.evidence}</td>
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
