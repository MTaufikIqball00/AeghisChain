"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface Contract { id: string; name: string; filename: string; }
interface Invariant {
  id: string;
  contract_id: string;
  name: string;
  property_expression: string;
  rationale: string;
  status: string;
}

export default function InvariantsPage() {
  const [contracts, setContracts] = useState<Contract[]>([]);
  const [invariants, setInvariants] = useState<Invariant[]>([]);
  const [contractId, setContractId] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function load() {
    try {
      const [c, inv] = await Promise.all([
        apiFetch<{ items: Contract[] }>("/api/v1/contracts"),
        apiFetch<{ items: Invariant[] }>("/api/v1/invariants"),
      ]);
      setContracts(c.items);
      setInvariants(inv.items);
      if (!contractId && c.items.length > 0) setContractId(c.items[0].id);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load invariants");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function handleGenerate() {
    setError(null);
    try {
      await apiFetch("/api/v1/invariants/generate", {
        method: "POST",
        body: JSON.stringify({ contract_id: contractId }),
      });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to generate candidate invariants");
    }
  }

  return (
    <div>
      <PageHeader
        title="Invariant Testing"
        subtitle="Candidate protocol invariants derived from contract accounting and access-control patterns. Review against protocol spec."
        action={
          <div className="flex items-center gap-2">
            <select
              aria-label="Target contract for invariant generation"
              value={contractId}
              onChange={(e) => setContractId(e.target.value)}
              className="px-2.5 py-1.5 text-xs rounded bg-[#11151d] border border-[#232b3a]"
            >
              <option value="">Select contract...</option>
              {contracts.map((c) => (
                <option key={c.id} value={c.id}>{c.name}</option>
              ))}
            </select>
            <button
              type="button"
              disabled={!contractId}
              onClick={handleGenerate}
              className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
            >
              Generate Candidates
            </button>
          </div>
        }
      />
      {error && <ErrorBanner message={error} />}

      {invariants.length === 0 ? (
        <EmptyState
          title="No candidate invariants generated"
          description="Select a contract above and click Generate Candidates."
        />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
          {invariants.map((inv) => (
            <Card key={inv.id}>
              <div className="flex items-center justify-between gap-2 mb-2">
                <span className="text-xs font-semibold font-mono text-[#e6ebf2]">{inv.name}</span>
                <StatusBadge status={inv.status} />
              </div>
              <pre className="text-[11px] font-mono bg-[#090b0f] p-2 rounded border border-[#232b3a] text-sky-300 overflow-x-auto mb-2">
                {inv.property_expression}
              </pre>
              <p className="text-xs text-[#93a0b4]">{inv.rationale}</p>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
