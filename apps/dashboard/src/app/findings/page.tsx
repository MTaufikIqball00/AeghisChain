"use client";

import React, { useEffect, useMemo, useState } from "react";
import { Search } from "lucide-react";
import { apiFetch } from "@/lib/api";
import {
  Card,
  CopyButton,
  EmptyState,
  ErrorBanner,
  PageHeader,
  SeverityBadge,
  StatusBadge,
} from "@/components/UiKit";
import { useToast } from "@/components/ToastProvider";

interface Finding {
  id: string;
  contract_id: string;
  rule_id: string;
  title: string;
  category: string;
  severity: string;
  confidence: number;
  verification_status: string;
  file_path: string;
  line_start: number;
  evidence_snippet: string;
  explanation: string;
  remediation: string;
  source_tool: string;
}

export default function FindingsPage() {
  const { toast } = useToast();
  const [findings, setFindings] = useState<Finding[]>([]);
  const [sevFilter, setSevFilter] = useState("");
  const [statusFilter, setStatusFilter] = useState("");
  const [query, setQuery] = useState("");
  const [error, setError] = useState<string | null>(null);

  async function load(sev = sevFilter) {
    try {
      const q = sev ? `?severity=${sev}` : "";
      const res = await apiFetch<{ items: Finding[] }>(`/api/v1/findings${q}`);
      setFindings(res.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load findings");
    }
  }

  useEffect(() => {
    load();
  }, []);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return findings.filter((f) => {
      if (statusFilter && f.verification_status !== statusFilter) return false;
      if (!q) return true;
      return (
        f.rule_id.toLowerCase().includes(q) ||
        f.title.toLowerCase().includes(q) ||
        f.category.toLowerCase().includes(q) ||
        f.file_path.toLowerCase().includes(q)
      );
    });
  }, [findings, statusFilter, query]);

  async function updateStatus(id: string, verification_status: string) {
    setError(null);
    try {
      await apiFetch(`/api/v1/findings/${id}/status`, {
        method: "PATCH",
        body: JSON.stringify({ verification_status }),
      });
      toast({ title: "Status updated", description: verification_status, variant: "success" });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Status update failed");
    }
  }

  async function openIncident(finding_id: string) {
    setError(null);
    try {
      await apiFetch("/api/v1/incidents", {
        method: "POST",
        body: JSON.stringify({ finding_id }),
      });
      toast({
        title: "Incident opened in War Room",
        description: "Awaiting human responder approval",
        variant: "info",
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to open incident");
    }
  }

  async function draftPatch(finding_id: string) {
    setError(null);
    try {
      await apiFetch("/api/v1/patches", {
        method: "POST",
        body: JSON.stringify({ finding_id }),
      });
      toast({
        title: "Patch & regression test drafted",
        description: "Ready for review in Patch & PR Review",
        variant: "success",
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to draft patch");
    }
  }

  return (
    <div>
      <PageHeader
        title="Security Findings"
        subtitle="Evidence-backed vulnerability findings with explicit verification lifecycle states."
        provenance={`${filtered.length} SHOWN`}
        action={
          <div className="flex flex-wrap items-center gap-2">
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-[#93a0b4] absolute left-2.5 top-2" />
              <input
                aria-label="Search findings"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Search rule, file, title..."
                className="pl-8 pr-3 py-1.5 text-xs rounded bg-[#11151d] border border-[#232b3a] w-48"
              />
            </div>
            <select
              aria-label="Filter by severity"
              value={sevFilter}
              onChange={(e) => {
                setSevFilter(e.target.value);
                load(e.target.value);
              }}
              className="px-2.5 py-1.5 text-xs rounded bg-[#11151d] border border-[#232b3a]"
            >
              <option value="">All Severities</option>
              <option value="CRITICAL">CRITICAL</option>
              <option value="HIGH">HIGH</option>
              <option value="MEDIUM">MEDIUM</option>
              <option value="LOW">LOW</option>
            </select>
            <select
              aria-label="Filter by verification status"
              value={statusFilter}
              onChange={(e) => setStatusFilter(e.target.value)}
              className="px-2.5 py-1.5 text-xs rounded bg-[#11151d] border border-[#232b3a]"
            >
              <option value="">All States</option>
              {[
                "DETECTED",
                "NEEDS_REVIEW",
                "REPRODUCED_LOCALLY",
                "VERIFIED",
                "FALSE_POSITIVE",
                "FIXED",
                "REGRESSION_TESTED",
              ].map((st) => (
                <option key={st} value={st}>
                  {st}
                </option>
              ))}
            </select>
          </div>
        }
      />
      {error && <ErrorBanner message={error} />}

      {filtered.length === 0 ? (
        <EmptyState
          title="No matching findings"
          description="Run an audit on a registered smart contract or clear active filters."
        />
      ) : (
        <div className="space-y-3">
          {filtered.map((f) => (
            <Card key={f.id}>
              <div className="flex flex-wrap items-center justify-between gap-2 mb-2">
                <div className="flex flex-wrap items-center gap-2">
                  <SeverityBadge severity={f.severity} />
                  <StatusBadge status={f.verification_status} />
                  <span className="font-mono text-[11px] text-[#93a0b4]">{f.rule_id}</span>
                  <span className="text-xs font-semibold text-[#e6ebf2]">{f.title}</span>
                </div>
                <div className="flex items-center gap-2">
                  <span className="text-[11px] font-mono text-[#93a0b4]">
                    {f.file_path}:{f.line_start} · conf {(f.confidence * 100).toFixed(0)}% · {f.source_tool}
                  </span>
                  <CopyButton text={f.evidence_snippet} label="Copy" />
                </div>
              </div>
              <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] overflow-x-auto text-slate-300 mb-2">
                {f.evidence_snippet}
              </pre>
              <p className="text-xs text-[#93a0b4] mb-1">{f.explanation}</p>
              <p className="text-xs text-emerald-300/90 mb-3">
                <strong>Remediation:</strong> {f.remediation}
              </p>
              <div className="flex flex-wrap items-center gap-2 pt-2 border-t border-[#232b3a]">
                <select
                  aria-label="Update verification status"
                  value={f.verification_status}
                  onChange={(e) => updateStatus(f.id, e.target.value)}
                  className="px-2 py-1 text-[11px] font-mono rounded bg-[#090b0f] border border-[#232b3a]"
                >
                  {[
                    "DETECTED",
                    "NEEDS_REVIEW",
                    "REPRODUCED_LOCALLY",
                    "VERIFIED",
                    "FALSE_POSITIVE",
                    "FIXED",
                    "REGRESSION_TESTED",
                  ].map((st) => (
                    <option key={st} value={st}>
                      {st}
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={() => openIncident(f.id)}
                  className="px-2.5 py-1 text-[11px] rounded border border-amber-500/40 bg-amber-500/10 text-amber-300 hover:bg-amber-500/20 transition-colors"
                >
                  Open Incident
                </button>
                <button
                  type="button"
                  onClick={() => draftPatch(f.id)}
                  className="px-2.5 py-1 text-[11px] rounded border border-sky-500/40 bg-sky-500/10 text-sky-300 hover:bg-sky-500/20 transition-colors"
                >
                  Draft Patch &amp; Test
                </button>
              </div>
            </Card>
          ))}
        </div>
      )}
    </div>
  );
}
