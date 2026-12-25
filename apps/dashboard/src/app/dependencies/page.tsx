"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, SeverityBadge } from "@/components/UiKit";

interface Project { id: string; name: string; }
interface DepFinding {
  id: string;
  ecosystem: string;
  package_name: string;
  version_spec: string;
  classification: string;
  severity: string;
  description: string;
  remediation: string;
}

export default function DependenciesPage() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [items, setItems] = useState<DepFinding[]>([]);
  const [projectId, setProjectId] = useState("");
  const [ecosystem, setEcosystem] = useState("npm");
  const [manifest, setManifest] = useState(`{\n  "dependencies": {\n    "@openzeppelin/contracts": "^4.1.0",\n    "custom-lib": "latest"\n  }\n}`);
  const [error, setError] = useState<string | null>(null);

  async function load() {
    try {
      const [p, d] = await Promise.all([
        apiFetch<{ items: Project[] }>("/api/v1/projects"),
        apiFetch<{ items: DepFinding[] }>("/api/v1/dependencies"),
      ]);
      setProjects(p.items);
      setItems(d.items);
      if (!projectId && p.items.length > 0) setProjectId(p.items[0].id);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load dependencies");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function handleScan(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    try {
      await apiFetch("/api/v1/dependencies/scan", {
        method: "POST",
        body: JSON.stringify({
          project_id: projectId,
          ecosystem,
          manifest_content: manifest,
        }),
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Dependency scan failed");
    }
  }

  return (
    <div>
      <PageHeader
        title="Dependency Security Scanner"
        subtitle="Analyze Solidity npm manifests and Rust Cargo manifests for known vulnerable, unpinned, or outdated dependencies."
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <Card title="Scan Manifest">
          <form onSubmit={handleScan} className="space-y-3">
            <div className="grid grid-cols-2 gap-3">
              <select
                aria-label="Target project for dependency scan"
                required
                value={projectId}
                onChange={(e) => setProjectId(e.target.value)}
                className="px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              >
                <option value="">Select project...</option>
                {projects.map((p) => (
                  <option key={p.id} value={p.id}>{p.name}</option>
                ))}
              </select>
              <select
                aria-label="Package ecosystem"
                value={ecosystem}
                onChange={(e) => setEcosystem(e.target.value)}
                className="px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              >
                <option value="npm">npm / Solidity</option>
                <option value="cargo">Cargo / Rust</option>
              </select>
            </div>
            <textarea
              rows={8}
              value={manifest}
              onChange={(e) => setManifest(e.target.value)}
              className="w-full px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
            />
            <button
              type="submit"
              disabled={!projectId}
              className="w-full py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
            >
              Scan Dependencies
            </button>
          </form>
        </Card>

        <Card title={`Flagged Dependencies (${items.length})`}>
          {items.length === 0 ? (
            <EmptyState
              title="No dependency advisories"
              description="Submit a package.json or Cargo.toml manifest to inspect dependency risk."
            />
          ) : (
            <div className="space-y-2.5">
              {items.map((d) => (
                <div key={d.id} className="p-3 rounded border border-[#232b3a] bg-[#0d1017]">
                  <div className="flex items-center gap-2 mb-1">
                    <SeverityBadge severity={d.severity} />
                    <span className="font-mono text-xs text-[#e6ebf2]">{d.package_name}@{d.version_spec}</span>
                    <span className="text-[10px] font-mono text-sky-300">{d.classification}</span>
                  </div>
                  <p className="text-xs text-[#93a0b4]">{d.description}</p>
                  <p className="text-xs text-emerald-300/90 mt-1">{d.remediation}</p>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>
    </div>
  );
}
