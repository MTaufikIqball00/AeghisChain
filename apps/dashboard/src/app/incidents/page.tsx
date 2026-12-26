"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import {
  Card,
  EmptyState,
  ErrorBanner,
  PageHeader,
  SeverityBadge,
  StatusBadge,
} from "@/components/UiKit";
import { useToast } from "@/components/ToastProvider";

interface TimelineEvent {
  timestamp: string;
  event: string;
  details: string;
}

interface Incident {
  id: string;
  title: string;
  severity: string;
  status: string;
  root_cause: string;
  containment_plan: string;
  evidence_summary: string;
  timeline_json: string;
  human_approval_required: boolean;
  approved_by?: string | null;
}

function parseTimeline(raw: string): TimelineEvent[] {
  try {
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export default function IncidentsPage() {
  const { toast } = useToast();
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
      toast({
        title: "Containment plan approved",
        description: "Recorded human approval in audit log",
        variant: "success",
      });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Approval failed (ADMIN/RESPONDER required)");
    }
  }

  return (
    <div>
      <PageHeader
        title="Incident War Room"
        subtitle="Human-in-the-loop incident containment with structured timeline. Autonomous production pausing or transaction signing is strictly disabled."
      />
      {error && <ErrorBanner message={error} />}

      {incidents.length === 0 ? (
        <EmptyState
          title="No active security incidents"
          description="Open an incident from any high-confidence finding on the Security Findings page."
        />
      ) : (
        <div className="space-y-4">
          {incidents.map((inc) => {
            const timeline = parseTimeline(inc.timeline_json);
            return (
              <Card key={inc.id}>
                <div className="flex flex-wrap items-center justify-between gap-2 mb-3">
                  <div className="flex flex-wrap items-center gap-2">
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
                      className="px-3 py-1 text-xs font-medium rounded bg-amber-500 text-slate-950 hover:bg-amber-400 transition-colors"
                    >
                      Approve Containment Plan
                    </button>
                  )}
                </div>

                <p className="text-xs text-[#93a0b4] mb-3">{inc.root_cause}</p>

                <div className="grid grid-cols-1 lg:grid-cols-2 gap-3">
                  <div>
                    <div className="text-[10px] font-mono uppercase tracking-wider text-[#93a0b4] mb-1.5">
                      Containment Playbook
                    </div>
                    <pre className="text-[11px] font-mono bg-[#090b0f] p-2.5 rounded border border-[#232b3a] text-slate-300 whitespace-pre-wrap">
                      {inc.containment_plan}
                    </pre>
                  </div>

                  <div>
                    <div className="text-[10px] font-mono uppercase tracking-wider text-[#93a0b4] mb-1.5">
                      Incident Timeline
                    </div>
                    <ol className="relative border-l border-[#2b364a] ml-2 space-y-2.5 pl-4 py-1">
                      {timeline.map((ev, idx) => (
                        <li key={idx} className="relative">
                          <span className="w-2 h-2 rounded-full bg-sky-400 absolute -left-[21px] top-1.5" />
                          <div className="flex items-center gap-2 text-[11px] font-mono">
                            <span className="text-sky-300 font-semibold">{ev.event}</span>
                            <span className="text-[10px] text-[#93a0b4]">
                              {new Date(ev.timestamp).toLocaleTimeString()}
                            </span>
                          </div>
                          <p className="text-[11px] text-[#93a0b4] mt-0.5">{ev.details}</p>
                        </li>
                      ))}
                    </ol>
                  </div>
                </div>
              </Card>
            );
          })}
        </div>
      )}
    </div>
  );
}
