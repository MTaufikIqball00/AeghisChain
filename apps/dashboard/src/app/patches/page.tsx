"use client";

import React, { useEffect, useState } from "react";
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

interface Patch {
  id: string;
  title: string;
  unified_diff: string;
  regression_test_code: string;
  status: string;
  reviewed_by?: string | null;
}

function DiffViewer({ diff }: { diff: string }) {
  const lines = diff.split("\n");
  return (
    <div className="rounded border border-[#232b3a] bg-[#090b0f] overflow-x-auto font-mono text-[11px] py-1">
      {lines.map((line, i) => {
        const cls = line.startsWith("+") && !line.startsWith("+++")
          ? "bg-emerald-500/10 text-emerald-300"
          : line.startsWith("-") && !line.startsWith("---")
          ? "bg-red-500/10 text-red-300"
          : line.startsWith("@@")
          ? "bg-sky-500/10 text-sky-300"
          : "text-slate-300";
        return (
          <div key={i} className={`px-2.5 py-0.5 whitespace-pre ${cls}`}>
            {line || " "}
          </div>
        );
      })}
    </div>
  );
}

export default function PatchesPage() {
  const { toast } = useToast();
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
      toast({
        title: decision === "APPROVE" ? "Patch approved for PR" : "Patch rejected",
        variant: decision === "APPROVE" ? "success" : "info",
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
        subtitle="Color-coded unified diffs and regression tests generated for human review. Automated PR merging and deployment are disabled."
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
                <div className="flex flex-wrap items-center gap-2">
                  <StatusBadge status={p.status} />
                  <span className="text-xs font-semibold text-[#e6ebf2]">{p.title}</span>
                  {p.reviewed_by && (
                    <span className="text-[11px] font-mono text-[#93a0b4]">
                      · reviewed by {p.reviewed_by}
                    </span>
                  )}
                </div>
                <div className="flex gap-2">
                  <button
                    type="button"
                    onClick={() => review(p.id, "APPROVE")}
                    className="px-2.5 py-1 text-xs rounded bg-emerald-500/15 text-emerald-300 border border-emerald-500/40 hover:bg-emerald-500/25 transition-colors"
                  >
                    Approve for PR
                  </button>
                  <button
                    type="button"
                    onClick={() => review(p.id, "REJECT")}
                    className="px-2.5 py-1 text-xs rounded bg-red-500/15 text-red-300 border border-red-500/40 hover:bg-red-500/25 transition-colors"
                  >
                    Reject
                  </button>
                </div>
              </div>
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
                <div>
                  <div className="flex items-center justify-between mb-1">
                    <span className="text-[11px] font-mono text-[#93a0b4]">Unified Diff</span>
                    <CopyButton text={p.unified_diff} label="Copy Diff" />
                  </div>
                  <DiffViewer diff={p.unified_diff} />
                </div>
                <div>
                  <div className="flex items-center justify-between mb-1">
                    <span className="text-[11px] font-mono text-[#93a0b4]">Regression Test</span>
                    <CopyButton text={p.regression_test_code} label="Copy Test" />
                  </div>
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
