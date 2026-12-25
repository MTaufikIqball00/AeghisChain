"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface Patch {
  id: string;
  title: string;
  unified_diff: string;
  regression_test_code: string;
  status: string;
  reviewed_by?: string | null;
}

export default function PatchesPage() {
  const [patches, setPatches] = useState<Patch[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    try {
      const res = await apiFetch<{ items: Patch[] }>("/api/v1/patches");
      setPatches(res.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load patch proposals");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function review(id: string, decision: "APPROVE" | "REJECT") {
    setError(null);
    try {
      await apiFetch(`/api/v1/patches/${id}/review`, {
        method: "POST",
        body: JSON.stringify({ decision, notes: `Human ${decision} via dashboard` }),
      });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Patch review failed");
    }
  }

  return (
    <div>
      <PageHeader
        title="Patch & Pull Request Review"
        subtitle="Draft unified diffs and regression tests generated for human review. Automated PR merging and deployment are disabled."
      />
      {error && <ErrorBanner message={error} />}

      {patches.length === 0 ? (
        <EmptyState
          title="No patch proposals drafted"
          description="Click Draft Patch & Test on any finding in Security Findings."
        />
      ) : (
        <div className="space-y-4">
          {patches.map((p) => (
            <Card key={p.id}>
              <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
                <div className="flex items-center gap-2">
                  <StatusBadge status={p.status} />
                  <span className="text-xs font-semibold text-[#e6ebf2]">{p.title}</span>
                </div>
                <div className="flex gap-2">
                  <button
                    type="button"
                    onClick={() => review(p.id, "APPROVE")}
                    className="px-2.5 py-1 text-xs rounded bg-emerald-500/15 text-emerald-300 border border-emerald-500/40 hover:bg-emerald-500/25"
                  >
                    Approve for PR
                  </button>
                  <button
                    type="button"
                    onClick={() => review(p.id, "REJECT")}
                    className="px-2.5 py-1 text-xs rounded bg-red-500/15 text-red-300 border border-red-500/40 hover:bg-red-500/25"
                  >
                    Reject
                  </button>
                </div>
              </div>
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
                <div>
                  <div className="text-[11px] font-mono text-[#93a0b4] mb-1">Unified Diff</div>
                  <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] overflow-x-auto text-slate-300">
                    {p.unified_diff}
                  </pre>
                </div>
                <div>
                  <div className="text-[11px] font-mono text-[#93a0b4] mb-1">Regression Test</div>
                  <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] overflow-x-auto text-sky-300/90">
                    {p.regression_test_code}
                  </pre>
                </div>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
