"use client";

import React, { useEffect, useState } from "react";
import { Download } from "lucide-react";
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
interface SemanticSummary {
  language: string;
  function_count: number;
  privileged_functions: string[];
  external_call_sites: number;
  value_transfer_sites: number;
  proxy_indicators: string[];
  oracle_indicators: string[];
}

const PRESETS = [
  {
    key: "vuln_sol",
    label: "VulnerableVault.sol",
    name: "VulnerableVault",
    filename: "VulnerableVault.sol",
    code: `// SPDX-License-Identifier: MIT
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
}`,
  },
  {
    key: "secure_sol",
    label: "SecureVault.sol",
    name: "SecureVault",
    filename: "SecureVault.sol",
    code: `// SPDX-License-Identifier: MIT
pragma solidity 0.8.24;

contract SecureVault {
    mapping(address => uint256) public balances;
    address public owner;
    bool private locked;

    modifier nonReentrant() {
        require(!locked, "reentrant");
        locked = true;
        _;
        locked = false;
    }

    function deposit() external payable {
        balances[msg.sender] += msg.value;
    }

    function withdraw(uint256 amount) external nonReentrant {
        require(balances[msg.sender] >= amount, "insufficient");
        balances[msg.sender] -= amount;
        (bool ok, ) = msg.sender.call{value: amount}("");
        require(ok, "failed");
    }
}`,
  },
  {
    key: "anchor_rs",
    label: "VulnerableAnchorVault.rs",
    name: "VulnerableAnchorVault",
    filename: "VulnerableAnchorVault.rs",
    code: `use anchor_lang::prelude::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod vulnerable_anchor_vault {
    use super::*;
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        let vault = &mut ctx.accounts.vault;
        vault.balance -= amount;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault: Account<'info, VaultState>,
    pub authority: AccountInfo<'info>,
}

#[account]
pub struct VaultState {
    pub authority: Pubkey,
    pub balance: u64,
}`,
  },
];

export default function AuditPage() {
  const { toast } = useToast();
  const [projects, setProjects] = useState<Project[]>([]);
  const [contracts, setContracts] = useState<Contract[]>([]);
  const [projectId, setProjectId] = useState("");
  const [name, setName] = useState(PRESETS[0].name);
  const [filename, setFilename] = useState(PRESETS[0].filename);
  const [sourceCode, setSourceCode] = useState(PRESETS[0].code);
  const [enableAi, setEnableAi] = useState(false);
  const [lastFindings, setLastFindings] = useState<Finding[]>([]);
  const [lastSemantic, setLastSemantic] = useState<SemanticSummary | null>(null);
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
      toast({ title: "Contract registered", description: filename, variant: "success" });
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
        semantic_summary: SemanticSummary;
      }>("/api/v1/audits", {
        method: "POST",
        body: JSON.stringify({ contract_id: contractId, enable_ai: enableAi }),
      });
      setLastSummary(`${res.audit_job.summary} [AI: ${res.audit_job.ai_provider_status}]`);
      setLastFindings(res.findings);
      setLastSemantic(res.semantic_summary);
      toast({
        title: "Audit completed",
        description: `${res.findings.length} finding(s) recorded`,
        variant: "success",
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Audit execution failed");
    } finally {
      setBusy(false);
    }
  }

  async function handleExportReport(contract: Contract) {
    setError(null);
    try {
      const res = await apiFetch<{ filename: string; markdown: string }>(
        `/api/v1/reports/${contract.id}`
      );
      const blob = new Blob([res.markdown], { type: "text/markdown;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `${res.filename}-security-report.md`;
      a.click();
      URL.revokeObjectURL(url);
      toast({
        title: "Markdown report exported",
        description: `${res.filename}-security-report.md`,
        variant: "success",
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : "Report export failed");
    }
  }

  return (
    <div>
      <PageHeader
        title="Smart Contract Audit Engine"
        subtitle="Upload Solidity or Rust (Anchor / Solana / CosmWasm) source code for 15-rule static, semantic, and optional local-AI analysis."
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4 mb-6">
        <Card
          title="Register Contract Source"
          action={
            <div className="flex flex-wrap gap-1.5">
              {PRESETS.map((p) => (
                <button
                  key={p.key}
                  type="button"
                  onClick={() => {
                    setName(p.name);
                    setFilename(p.filename);
                    setSourceCode(p.code);
                  }}
                  className="px-2 py-0.5 text-[10px] font-mono rounded border border-[#232b3a] bg-[#0d1017] hover:border-sky-500/40 text-[#93a0b4] hover:text-sky-300 transition-colors"
                >
                  {p.label}
                </button>
              ))}
            </div>
          }
        >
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
              className="w-full py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50 transition-colors"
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
            <div className="space-y-2 max-h-[380px] overflow-y-auto pr-1">
              {contracts.map((c) => (
                <div
                  key={c.id}
                  className="p-3 rounded border border-[#232b3a] bg-[#0d1017] hover:border-[#33415a] transition-colors flex flex-wrap items-center justify-between gap-2"
                >
                  <div className="min-w-0">
                    <div className="text-xs font-medium text-[#e6ebf2] truncate">
                      {c.name} <span className="font-mono text-[#93a0b4]">({c.filename})</span>
                    </div>
                    <div className="text-[11px] font-mono text-sky-300 mt-0.5">
                      {c.framework} · sha256:{c.source_sha256.slice(0, 10)}
                    </div>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => handleExportReport(c)}
                      title="Export Markdown Security Report"
                      className="inline-flex items-center gap-1 px-2.5 py-1.5 text-[11px] rounded border border-[#232b3a] bg-[#11151d] text-[#93a0b4] hover:text-[#e6ebf2] hover:border-[#33415a] transition-colors"
                    >
                      <Download className="w-3 h-3" />
                      Report
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => handleRunAudit(c.id)}
                      className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500/15 text-sky-300 border border-sky-500/40 hover:bg-sky-500/25 transition-colors"
                    >
                      Run Audit
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </Card>
      </div>

      {lastSemantic && (
        <Card title="Semantic Attack Surface Summary" className="mb-4">
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs font-mono mb-3">
            <div className="p-2.5 rounded bg-[#0d1017] border border-[#232b3a]">
              <div className="text-[10px] text-[#93a0b4]">Functions</div>
              <div className="text-base text-[#e6ebf2] font-semibold">{lastSemantic.function_count}</div>
            </div>
            <div className="p-2.5 rounded bg-[#0d1017] border border-[#232b3a]">
              <div className="text-[10px] text-[#93a0b4]">Privileged Fns</div>
              <div className="text-base text-amber-300 font-semibold">{lastSemantic.privileged_functions.length}</div>
            </div>
            <div className="p-2.5 rounded bg-[#0d1017] border border-[#232b3a]">
              <div className="text-[10px] text-[#93a0b4]">External Calls</div>
              <div className="text-base text-sky-300 font-semibold">{lastSemantic.external_call_sites}</div>
            </div>
            <div className="p-2.5 rounded bg-[#0d1017] border border-[#232b3a]">
              <div className="text-[10px] text-[#93a0b4]">Value Transfers</div>
              <div className="text-base text-orange-300 font-semibold">{lastSemantic.value_transfer_sites}</div>
            </div>
          </div>
          {(lastSemantic.proxy_indicators.length > 0 || lastSemantic.oracle_indicators.length > 0) && (
            <div className="flex flex-wrap gap-2 text-[11px] font-mono">
              {lastSemantic.proxy_indicators.map((ind) => (
                <span key={ind} className="px-2 py-0.5 rounded bg-amber-500/10 border border-amber-500/30 text-amber-300">
                  proxy:{ind}
                </span>
              ))}
              {lastSemantic.oracle_indicators.map((ind) => (
                <span key={ind} className="px-2 py-0.5 rounded bg-sky-500/10 border border-sky-500/30 text-sky-300">
                  oracle:{ind}
                </span>
              ))}
            </div>
          )}
        </Card>
      )}

      {lastSummary && (
        <Card title="Latest Audit Execution Output">
          <p className="text-xs text-[#e6ebf2] mb-4 font-mono">{lastSummary}</p>
          {lastFindings.length === 0 ? (
            <p className="text-xs text-emerald-300">No issues flagged by deterministic rules.</p>
          ) : (
            <div className="space-y-3">
              {lastFindings.map((f) => (
                <div key={f.id} className="p-3 rounded border border-[#232b3a] bg-[#0d1017]">
                  <div className="flex flex-wrap items-center justify-between gap-2 mb-1.5">
                    <div className="flex flex-wrap items-center gap-2">
                      <SeverityBadge severity={f.severity} />
                      <StatusBadge status={f.verification_status} />
                      <span className="font-mono text-[11px] text-[#93a0b4]">{f.rule_id}</span>
                      <span className="text-xs font-semibold text-[#e6ebf2]">{f.title}</span>
                    </div>
                    <CopyButton text={f.evidence_snippet} label="Copy Code" />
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
