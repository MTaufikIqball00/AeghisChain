"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, ErrorBanner, PageHeader } from "@/components/UiKit";

interface AuditLog {
  id: string;
  action: string;
  resource_type: string;
  details: string;
  created_at: string;
}

export default function SettingsPage() {
  const [health, setHealth] = useState<Record<string, unknown> | null>(null);
  const [logs, setLogs] = useState<AuditLog[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiFetch<Record<string, unknown>>("/api/v1/system/health")
      .then(setHealth)
      .catch((e) => setError(e instanceof Error ? e.message : "Failed to load system health"));
    apiFetch<{ items: AuditLog[] }>("/api/v1/system/audit-logs")
      .then((res) => setLogs(res.items))
      .catch(() => {});
  }, []);

  return (
    <div>
      <PageHeader
        title="System Health & Audit Logs"
        subtitle="Live backend diagnostics, collision-free port allocation, and immutable RBAC security audit log."
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card title="Raw System Health Snapshot">
          <pre className="text-[11px] font-mono bg-[#090b0f] p-3 rounded border border-[#232b3a] overflow-x-auto text-slate-300 max-h-[420px]">
            {health ? JSON.stringify(health, null, 2) : "Loading..."}
          </pre>
        </Card>

        <Card title={`Security Audit Logs (${logs.length})`}>
          {logs.length === 0 ? (
            <p className="text-xs text-[#93a0b4]">Sign in to view recorded RBAC &amp; operational audit logs.</p>
          ) : (
            <div className="space-y-2 max-h-[420px] overflow-y-auto">
              {logs.map((l) => (
                <div key={l.id} className="p-2 rounded bg-[#0d1017] border border-[#232b3a] text-xs font-mono">
                  <div className="flex justify-between text-sky-300">
                    <span>{l.action}</span>
                    <span className="text-[#93a0b4] text-[10px]">
                      {new Date(l.created_at).toLocaleTimeString()}
                    </span>
                  </div>
                  <div className="text-[11px] text-[#93a0b4] mt-0.5">
                    {l.resource_type}: {l.details}
                  </div>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>
    </div>
  );
}
