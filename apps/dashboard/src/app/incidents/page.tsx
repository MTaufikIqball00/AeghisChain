"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, SeverityBadge, StatusBadge } from "@/components/UiKit";

interface Incident {
  id: string;
  title: string;
  severity: string;
  status: string;
  root_cause: string;
  containment_plan: string;
  evidence_summary: string;
  human_approval_required: boolean;
  approved_by?: string | null;
}

export default function IncidentsPage() {
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    try {
      const res = await apiFetch<{ items: Incident[] }>("/api/v1/incidents");
      setIncidents(res.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load incidents");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function approve(id: string) {
    setError(null);
    try {
      await apiFetch(`/api/v1/incidents/${id}/approve`, { method: "POST" });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Approval failed (ADMIN/RESPONDER required)");
    }
  }

  return (
    <div>
      <PageHeader
        title="Incident War Room"
        subtitle="Human-in-the-loop incident containment. Autonomous production pausing or transaction signing is strictly disabled."
      />
      {error && <ErrorBanner message={error} />}

      {incidents.length === 0 ? (
        <EmptyState
          title="No active security incidents"
          description="Open an incident from any high-confidence finding on the Security Findings page."
        />
      ) : (
        <div className="space-y-3">
          {incidents.map((inc) => (
            <Card key={inc.id}>
              <div className="flex flex-wrap items-center justify-between gap-2 mb-2">
                <div className="flex items-center gap-2">
                  <SeverityBadge severity={inc.severity} />
                  <StatusBadge status={inc.status} />
                  <span className="text-xs font-semibold text-[#e6ebf2]">{inc.title}</span>
                </div>
                {inc.approved_by ? (
                  <span className="text-[11px] font-mono text-emerald-300">
                    Approved by {inc.approved_by}
                  </span>
                ) : (
                  <button
                    type="button"
                    onClick={() => approve(inc.id)}
                    className="px-3 py-1 text-xs font-medium rounded bg-amber-500 text-slate-950 hover:bg-amber-400"
                  >
                    Approve Containment Plan
                  </button>
                )}
              </div>
              <p className="text-xs text-[#93a0b4] mb-2">{inc.root_cause}</p>
              <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] text-slate-300 whitespace-pre-wrap">
                {inc.containment_plan}
              </pre>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
