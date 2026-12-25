"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface Contract { id: string; name: string; filename: string; }
interface Finding { id: string; contract_id: string; rule_id: string; title: string; }
interface SimRun {
  id: string;
  contract_id: string;
  sandbox_type: string;
  network_isolated: boolean;
  status: string;
  reproduced: boolean;
  duration_ms: number;
  execution_log: string;
  state_diff_json: string;
  created_at: string;
}

export default function SimulationsPage() {
  const [contracts, setContracts] = useState<Contract[]>([]);
  const [findings, setFindings] = useState<Finding[]>([]);
  const [runs, setRuns] = useState<SimRun[]>([]);
  const [contractId, setContractId] = useState("");
  const [findingId, setFindingId] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const [c, f, s] = await Promise.all([
        apiFetch<{ items: Contract[] }>("/api/v1/contracts"),
        apiFetch<{ items: Finding[] }>("/api/v1/findings"),
        apiFetch<{ items: SimRun[] }>("/api/v1/simulations"),
      ]);
      setContracts(c.items);
      setFindings(f.items);
      setRuns(s.items);
      if (!contractId && c.items.length > 0) setContractId(c.items[0].id);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load simulation data");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function runSim(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/simulations", {
        method: "POST",
        body: JSON.stringify({
          contract_id: contractId,
          finding_id: findingId || null,
          mode: "EXPLOIT_REPRODUCTION",
        }),
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Simulation failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Isolated Exploit Simulation"
        subtitle="Network-isolated local verification sandbox. Production RPCs and signing keys are strictly disabled."
      />
      {error && <ErrorBanner message={error} />}

      <Card title="Launch Isolated Verification Run" className="mb-6">
        <form onSubmit={runSim} className="grid grid-cols-1 md:grid-cols-3 gap-3 items-end">
          <div>
            <label className="block text-xs text-[#93a0b4] mb-1">Target Contract</label>
            <select
              required
              value={contractId}
              onChange={(e) => setContractId(e.target.value)}
              className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
            >
              <option value="">Select contract...</option>
              {contracts.map((c) => (
                <option key={c.id} value={c.id}>
                  {c.name} ({c.filename})
                </option>
              ))}
            </select>
          </div>
          <div>
            <label className="block text-xs text-[#93a0b4] mb-1">Finding to Reproduce (optional)</label>
            <select
              value={findingId}
              onChange={(e) => setFindingId(e.target.value)}
              className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
            >
              <option value="">Baseline invariant check</option>
              {findings
                .filter((f) => !contractId || f.contract_id === contractId)
                .map((f) => (
                  <option key={f.id} value={f.id}>
                    {f.rule_id} — {f.title}
                  </option>
                ))}
            </select>
          </div>
          <button
            type="submit"
            disabled={busy || !contractId}
            className="py-2 px-4 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            {busy ? "Running Sandbox..." : "Run Isolated Simulation"}
          </button>
        </form>
      </Card>

      {runs.length === 0 ? (
        <EmptyState
          title="No simulations executed yet"
          description="Select a contract and finding above to run an offline local verification."
        />
      ) : (
        <div className="space-y-3">
          {runs.map((r) => (
            <Card key={r.id}>
              <div className="flex flex-wrap items-center justify-between gap-2 mb-2">
                <div className="flex items-center gap-2">
                  <StatusBadge status={r.reproduced ? "REPRODUCED_LOCALLY" : "NOT_REPRODUCED"} />
                  <span className="text-xs font-mono text-sky-300">{r.sandbox_type}</span>
                  <span className="text-[11px] font-mono text-emerald-300">
                    {r.network_isolated ? "NETWORK_ISOLATED" : "NETWORK_ON"}
                  </span>
                </div>
                <span className="text-[11px] font-mono text-[#93a0b4]">{r.duration_ms}ms</span>
              </div>
              <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] overflow-x-auto text-slate-300 mb-2">
                {r.execution_log}
              </pre>
              <pre className="text-[11px] font-mono bg-[#090b0f] p-2 rounded border border-[#232b3a] overflow-x-auto text-amber-200/90">
                {r.state_diff_json}
              </pre>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
