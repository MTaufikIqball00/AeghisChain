"use client";

import React, { useState } from "react";
import { Check, Copy } from "lucide-react";

export function PageHeader({
  title,
  subtitle,
  provenance = "LIVE BACKEND API",
  action,
}: {
  title: string;
  subtitle: string;
  provenance?: string;
  action?: React.ReactNode;
}) {
  return (
    <div className="animate-fade-in flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6 pb-4 border-b border-[#232b3a]">
      <div>
        <div className="flex flex-wrap items-center gap-2.5">
          <h1 className="text-lg font-semibold tracking-tight text-[#e6ebf2]">
            {title}
          </h1>
          <span className="px-2 py-0.5 text-[10px] font-mono rounded border border-[#2b364a] bg-[#131822] text-[#93a0b4]">
            {provenance}
          </span>
        </div>
        <p className="text-xs text-[#93a0b4] mt-1">{subtitle}</p>
      </div>
      {action && <div className="shrink-0">{action}</div>}
    </div>
  );
}

export function SeverityBadge({ severity }: { severity: string }) {
  const s = severity.toUpperCase();
  const cls =
    s === "CRITICAL"
      ? "bg-red-500/15 text-red-400 border-red-500/40"
      : s === "HIGH"
      ? "bg-orange-500/15 text-orange-400 border-orange-500/40"
      : s === "MEDIUM"
      ? "bg-amber-500/15 text-amber-300 border-amber-500/40"
      : s === "LOW"
      ? "bg-sky-500/15 text-sky-300 border-sky-500/40"
      : "bg-slate-500/15 text-slate-300 border-slate-500/40";
  return (
    <span
      className={`inline-flex items-center px-2 py-0.5 text-[10px] font-mono font-semibold rounded border ${cls}`}
    >
      {s}
    </span>
  );
}

export function StatusBadge({ status }: { status: string }) {
  const s = status.toUpperCase();
  const cls =
    s.includes("VERIFIED") ||
    s.includes("APPROVED") ||
    s.includes("HEALTHY") ||
    s.includes("COMPLETED") ||
    s.includes("FIXED") ||
    s.includes("ONLINE")
      ? "bg-emerald-500/15 text-emerald-300 border-emerald-500/35"
      : s.includes("STALE") ||
        s.includes("REJECT") ||
        s.includes("ERROR") ||
        s.includes("OFFLINE")
      ? "bg-red-500/15 text-red-300 border-red-500/35"
      : s.includes("AWAITING") || s.includes("REVIEW") || s.includes("CANDIDATE")
      ? "bg-amber-500/15 text-amber-300 border-amber-500/35"
      : "bg-sky-500/15 text-sky-300 border-sky-500/35";
  return (
    <span
      className={`inline-flex items-center px-2 py-0.5 text-[10px] font-mono rounded border ${cls}`}
    >
      {s}
    </span>
  );
}

export function Card({
  title,
  action,
  children,
  className = "",
}: {
  title?: string;
  action?: React.ReactNode;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <section className={`surface-card animate-fade-in rounded-lg p-4 ${className}`}>
      {(title || action) && (
        <div className="flex items-center justify-between gap-2 mb-3">
          {title ? (
            <h2 className="text-xs font-semibold uppercase tracking-wider text-[#93a0b4]">
              {title}
            </h2>
          ) : (
            <span />
          )}
          {action}
        </div>
      )}
      {children}
    </section>
  );
}

export function CopyButton({
  text,
  label = "Copy",
}: {
  text: string;
  label?: string;
}) {
  const [copied, setCopied] = useState(false);

  async function handleCopy() {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {
      // Clipboard blocked in non-secure contexts
    }
  }

  return (
    <button
      type="button"
      onClick={handleCopy}
      className="inline-flex items-center gap-1 px-2 py-1 text-[10px] font-mono rounded border border-[#232b3a] bg-[#0d1017] text-[#93a0b4] hover:text-[#e6ebf2] hover:border-[#33415a] transition-colors"
    >
      {copied ? (
        <>
          <Check className="w-3 h-3 text-emerald-400" />
          <span className="text-emerald-300">Copied</span>
        </>
      ) : (
        <>
          <Copy className="w-3 h-3" />
          <span>{label}</span>
        </>
      )}
    </button>
  );
}

export function SkeletonCard({ lines = 3 }: { lines?: number }) {
  return (
    <div className="rounded-lg border border-[#232b3a] bg-[#11151d] p-4 animate-pulse space-y-2.5">
      <div className="h-3 w-28 rounded bg-[#1b2230]" />
      {Array.from({ length: lines }).map((_, i) => (
        <div
          key={i}
          className="h-3 rounded bg-[#171d28]"
          style={{ width: `${92 - i * 14}%` }}
        />
      ))}
    </div>
  );
}

export function SeverityDistributionBar({
  counts,
}: {
  counts: Record<string, number>;
}) {
  const segments = [
    { key: "CRITICAL", label: "Critical", color: "bg-red-500", text: "text-red-400" },
    { key: "HIGH", label: "High", color: "bg-orange-500", text: "text-orange-400" },
    { key: "MEDIUM", label: "Medium", color: "bg-amber-400", text: "text-amber-300" },
    { key: "LOW", label: "Low", color: "bg-sky-400", text: "text-sky-300" },
    { key: "INFORMATIONAL", label: "Info", color: "bg-slate-500", text: "text-slate-300" },
  ];
  const total = segments.reduce((acc, s) => acc + (counts[s.key] || 0), 0);

  return (
    <div>
      <div className="h-2.5 w-full rounded-full bg-[#090b0f] border border-[#232b3a] overflow-hidden flex">
        {total === 0 ? (
          <div className="w-full h-full bg-[#171d28]" />
        ) : (
          segments.map((seg) => {
            const val = counts[seg.key] || 0;
            if (val === 0) return null;
            const pct = (val / total) * 100;
            return (
              <div
                key={seg.key}
                style={{ width: `${pct}%` }}
                title={`${seg.label}: ${val}`}
                className={`${seg.color} transition-all duration-300`}
              />
            );
          })
        )}
      </div>
      <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1.5 text-[11px] font-mono">
        {segments.map((seg) => (
          <div key={seg.key} className="flex items-center gap-1.5">
            <span className={`w-2 h-2 rounded-full ${seg.color}`} />
            <span className="text-[#93a0b4]">{seg.label}:</span>
            <span className={`font-semibold ${seg.text}`}>{counts[seg.key] || 0}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

export function ErrorBanner({ message }: { message: string }) {
  return (
    <div
      role="alert"
      className="animate-fade-in mb-4 px-3.5 py-2.5 rounded-md border border-red-500/40 bg-red-500/10 text-xs text-red-300"
    >
      {message}
    </div>
  );
}

export function EmptyState({
  title,
  description,
}: {
  title: string;
  description: string;
}) {
  return (
    <div className="animate-fade-in py-10 px-4 text-center border border-dashed border-[#232b3a] rounded-lg bg-[#0d1017]">
      <div className="text-sm font-medium text-[#e6ebf2]">{title}</div>
      <p className="text-xs text-[#93a0b4] mt-1 max-w-md mx-auto">
        {description}
      </p>
    </div>
  );
}
