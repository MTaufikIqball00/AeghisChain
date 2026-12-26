"use client";

import React, { useEffect, useMemo, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { Search, CornerDownLeft, X } from "lucide-react";

export interface CommandItem {
  href: string;
  label: string;
  group: string;
  keywords: string;
}

const COMMAND_ITEMS: CommandItem[] = [
  { href: "/", label: "Security Operations Overview", group: "Overview", keywords: "home dashboard kpi metrics severity health" },
  { href: "/projects", label: "Smart Contract Projects", group: "Audit & Analysis", keywords: "repo protocol network create delete" },
  { href: "/audit", label: "Contract Audit Engine", group: "Audit & Analysis", keywords: "solidity rust anchor solana cosmwasm static semantic report markdown" },
  { href: "/findings", label: "Security Findings", group: "Audit & Analysis", keywords: "vulnerabilities reentrancy tx.origin critical high triage" },
  { href: "/dependencies", label: "Dependency Security Scanner", group: "Audit & Analysis", keywords: "npm cargo openzeppelin manifest advisory" },
  { href: "/simulations", label: "Isolated Exploit Simulation", group: "Verification", keywords: "sandbox reproduce local state diff" },
  { href: "/invariants", label: "Invariant Testing", group: "Verification", keywords: "solvency property fuzzing candidates" },
  { href: "/proxies-oracles", label: "Proxy & Oracle Monitor", group: "Live Monitoring", keywords: "eip1967 uups chainlink staleness price feed" },
  { href: "/monitor", label: "Live Blockchain Monitor", group: "Live Monitoring", keywords: "sepolia block transactions eth_call simulate watchlist" },
  { href: "/mempool", label: "Mempool Monitor", group: "Live Monitoring", keywords: "pending transactions shared node" },
  { href: "/forensics", label: "On-Chain Forensics Graph", group: "Live Monitoring", keywords: "wallet graph cluster edges funding svg" },
  { href: "/incidents", label: "Incident War Room", group: "Response & Ops", keywords: "containment timeline approval responder" },
  { href: "/patches", label: "Patch & PR Review", group: "Response & Ops", keywords: "diff regression test human review" },
  { href: "/integrations", label: "Free-First Integrations", group: "Response & Ops", keywords: "publicnode drpc ollama sqlite rpc" },
  { href: "/settings", label: "System Health & Audit Logs", group: "Response & Ops", keywords: "ports tools diagnostics logs" },
];

export function CommandPalette({
  open,
  onClose,
}: {
  open: boolean;
  onClose: () => void;
}) {
  const router = useRouter();
  const inputRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [selectedIdx, setSelectedIdx] = useState(0);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return COMMAND_ITEMS;
    return COMMAND_ITEMS.filter(
      (i) =>
        i.label.toLowerCase().includes(q) ||
        i.group.toLowerCase().includes(q) ||
        i.keywords.includes(q)
    );
  }, [query]);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelectedIdx(0);
      window.setTimeout(() => inputRef.current?.focus(), 20);
    }
  }, [open]);

  useEffect(() => {
    setSelectedIdx(0);
  }, [query]);

  if (!open) return null;

  function go(href: string) {
    router.push(href);
    onClose();
  }

  function handleKeyDown(e: React.KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      setSelectedIdx((prev) => (filtered.length ? (prev + 1) % filtered.length : 0));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setSelectedIdx((prev) =>
        filtered.length ? (prev - 1 + filtered.length) % filtered.length : 0
      );
    } else if (e.key === "Enter" && filtered[selectedIdx]) {
      e.preventDefault();
      go(filtered[selectedIdx].href);
    }
  }

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Quick navigation command palette"
      className="fixed inset-0 z-[60] bg-black/70 backdrop-blur-sm flex items-start justify-center pt-[14vh] px-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-lg rounded-xl border border-[#2b364a] bg-[#11151d] shadow-2xl overflow-hidden animate-scale-in"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={handleKeyDown}
      >
        <div className="flex items-center gap-2.5 px-3.5 py-3 border-b border-[#232b3a]">
          <Search className="w-4 h-4 text-[#93a0b4] shrink-0" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Jump to module, analyzer, monitor, or report..."
            className="flex-1 bg-transparent text-xs text-[#e6ebf2] placeholder:text-[#6e7c91] focus:outline-none"
          />
          <button
            type="button"
            aria-label="Close command palette"
            onClick={onClose}
            className="text-[#93a0b4] hover:text-white p-0.5"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="max-h-72 overflow-y-auto py-1.5">
          {filtered.length === 0 ? (
            <div className="py-8 text-center text-xs text-[#93a0b4]">
              No matching security modules.
            </div>
          ) : (
            filtered.map((item, idx) => {
              const active = idx === selectedIdx;
              return (
                <button
                  key={item.href}
                  type="button"
                  onMouseEnter={() => setSelectedIdx(idx)}
                  onClick={() => go(item.href)}
                  className={`w-full px-3.5 py-2 flex items-center justify-between text-left transition-colors ${
                    active
                      ? "bg-[#192130] text-sky-300"
                      : "text-[#e6ebf2] hover:bg-[#151b26]"
                  }`}
                >
                  <div>
                    <div className="text-xs font-medium">{item.label}</div>
                    <div className="text-[10px] font-mono text-[#93a0b4]">{item.group}</div>
                  </div>
                  {active && <CornerDownLeft className="w-3.5 h-3.5 text-sky-400" />}
                </button>
              );
            })
          )}
        </div>

        <div className="px-3.5 py-2 border-t border-[#232b3a] bg-[#0d1017] flex items-center justify-between text-[10px] font-mono text-[#93a0b4]">
          <span>↑↓ Navigate · Enter Open · Esc Close</span>
          <span>AEGISCHAIN</span>
        </div>
      </div>
    </div>
  );
}
