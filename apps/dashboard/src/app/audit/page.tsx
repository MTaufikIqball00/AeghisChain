"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, EmptyState, ErrorBanner, PageHeader, SeverityBadge, StatusBadge } from "@/components/UiKit";

interface Project { id: string; name: string; }
interface Contract {
  id: string;
  project_id: string;
  name: string;
  filename: string;
  language: string;
  framework: string;
  source_sha256: string;
}
interface Finding {
  id: string;
  rule_id: string;
  title: string;
  severity: string;
  line_start: number;
  verification_status: string;
  explanation: string;
  remediation: string;
  evidence_snippet: string;
}

const VULNERABLE_SAMPLE = `// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

contract VulnerableVault {
    mapping(address => uint256) public balances;
    address public owner;

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw(uint256 amount) external {
        require(balances[msg.sender] >= amount, "insufficient");
        (bool ok, ) = msg.sender.call{value: amount}("");
        require(ok, "failed");
        balances[msg.sender] -= amount;
    }

    function emergencySweep(address payable to) external {
        require(tx.origin == owner, "not owner");
        (bool ok, ) = to.call{value: address(this).balance}("");
        require(ok);
    }
}`;

export default function AuditPage() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [contracts, setContracts] = useState<Contract[]>([]);
  const [projectId, setProjectId] = useState("");
  const [name, setName] = useState("VulnerableVault");
  const [filename, setFilename] = useState("VulnerableVault.sol");
  const [sourceCode, setSourceCode] = useState(VULNERABLE_SAMPLE);
  const [enableAi, setEnableAi] = useState(false);
  const [lastFindings, setLastFindings] = useState<Finding[]>([]);
  const [lastSummary, setLastSummary] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const [pRes, cRes] = await Promise.all([
        apiFetch<{ items: Project[] }>("/api/v1/projects"),
        apiFetch<{ items: Contract[] }>("/api/v1/contracts"),
      ]);
      setProjects(pRes.items);
      setContracts(cRes.items);
      if (!projectId && pRes.items.length > 0) setProjectId(pRes.items[0].id);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load contracts");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function handleRegister(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/contracts", {
        method: "POST",
        body: JSON.stringify({
          project_id: projectId,
          name,
          filename,
          source_code: sourceCode,
        }),
      });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Registration failed");
    } finally {
      setBusy(false);
    }
  }

  async function handleRunAudit(contractId: string) {
    setError(null);
    setBusy(true);
    try {
      const res = await apiFetch<{
        audit_job: { summary: string; ai_provider_status: string };
        findings: Finding[];
      }>("/api/v1/audits", {
        method: "POST",
        body: JSON.stringify({ contract_id: contractId, enable_ai: enableAi }),
      });
      setLastSummary(`${res.audit_job.summary} [AI: ${res.audit_job.ai_provider_status}]`);
      setLastFindings(res.findings);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Audit execution failed");
    } finally {
      setBusy(false);
    }
  }

  return (
    <div>
      <PageHeader
        title="Smart Contract Audit Engine"
        subtitle="Upload Solidity or Rust (Anchor / Solana / CosmWasm) source code for deterministic static, semantic, and optional local-AI analysis."
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <Card title="Register Contract Source">
          <form onSubmit={handleRegister} className="space-y-3">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs text-[#93a0b4] mb-1">Project</label>
                <select
                  required
                  value={projectId}
                  onChange={(e) => setProjectId(e.target.value)}
                  className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
                >
                  <option value="">Select project...</option>
                  {projects.map((p) => (
                    <option key={p.id} value={p.id}>
                      {p.name}
                    </option>
                  ))}
                </select>
              </div>
              <div>
                <label className="block text-xs text-[#93a0b4] mb-1">Filename (.sol / .rs)</label>
                <input
                  required
                  value={filename}
                  onChange={(e) => setFilename(e.target.value)}
                  className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a] font-mono"
                />
              </div>
            </div>
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Contract Name</label>
              <input
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Source Code</label>
              <textarea
                rows={10}
                required
                value={sourceCode}
                onChange={(e) => setSourceCode(e.target.value)}
                className="w-full px-3 py-2 text-xs font-mono rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <button
              type="submit"
              disabled={busy || !projectId}
              className="w-full py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
            >
              Register Contract
            </button>
          </form>
        </Card>

        <Card title={`Registered Contracts (${contracts.length})`}>
          <div className="mb-3 flex items-center justify-between text-xs">
            <label className="inline-flex items-center gap-2 text-[#93a0b4]">
              <input
                type="checkbox"
                checked={enableAi}
                onChange={(e) => setEnableAi(e.target.checked)}
              />
              Enable optional local Ollama AI review (never auto-verifies)
            </label>
          </div>
          {contracts.length === 0 ? (
            <EmptyState
              title="No contracts registered"
              description="Register a Solidity or Rust contract on the left to execute security analysis."
            />
          ) : (
            <div className="space-y-2">
              {contracts.map((c) => (
                <div
                  key={c.id}
                  className="p-3 rounded border border-[#232b3a] bg-[#0d1017] flex items-center justify-between gap-3"
                >
                  <div className="min-w-0">
                    <div className="text-xs font-medium text-[#e6ebf2] truncate">
                      {c.name} <span className="font-mono text-[#93a0b4]">({c.filename})</span>
                    </div>
                    <div className="text-[11px] font-mono text-sky-300 mt-0.5">
                      {c.framework} · sha256:{c.source_sha256.slice(0, 10)}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => handleRunAudit(c.id)}
                    className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500/15 text-sky-300 border border-sky-500/40 hover:bg-sky-500/25 shrink-0"
                  >
                    Run Audit
                  </button>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>

      {lastSummary && (
        <Card title="Latest Audit Execution Output">
          <p className="text-xs text-[#e6ebf2] mb-4 font-mono">{lastSummary}</p>
          {lastFindings.length === 0 ? (
            <p className="text-xs text-emerald-300">No issues flagged by deterministic rules.</p>
          ) : (
            <div className="space-y-3">
              {lastFindings.map((f) => (
                <div key={f.id} className="p-3 rounded border border-[#232b3a] bg-[#0d1017]">
                  <div className="flex flex-wrap items-center gap-2 mb-1.5">
                    <SeverityBadge severity={f.severity} />
                    <StatusBadge status={f.verification_status} />
                    <span className="font-mono text-[11px] text-[#93a0b4]">{f.rule_id}</span>
                    <span className="text-xs font-semibold text-[#e6ebf2]">{f.title}</span>
                  </div>
                  <pre className="text-[11px] font-mono bg-[#090b0f] p-2 rounded border border-[#232b3a] overflow-x-auto text-slate-300 mb-2">
                    {f.evidence_snippet}
                  </pre>
                  <p className="text-xs text-[#93a0b4]">{f.explanation}</p>
                  <p className="text-xs text-emerald-300/90 mt-1">
                    <strong>Remediation:</strong> {f.remediation}
                  </p>
                </div>
              ))}
            </div>
          )}
        </Card>
      )}
    </div>
  );
}
