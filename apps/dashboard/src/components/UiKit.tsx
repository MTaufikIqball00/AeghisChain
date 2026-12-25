"use client";

import React from "react";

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
    <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 mb-6 pb-4 border-b border-[#232b3a]">
      <div>
        <div className="flex items-center gap-2.5">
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
    s.includes("FIXED")
      ? "bg-emerald-500/15 text-emerald-300 border-emerald-500/35"
      : s.includes("STALE") || s.includes("REJECT") || s.includes("ERROR")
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
  children,
  className = "",
}: {
  title?: string;
  children: React.ReactNode;
  className?: string;
}) {
  return (
    <section
      className={`rounded-lg border border-[#232b3a] bg-[#11151d] p-4 ${className}`}
    >
      {title && (
        <h2 className="text-xs font-semibold uppercase tracking-wider text-[#93a0b4] mb-3">
          {title}
        </h2>
      )}
      {children}
    </section>
  );
}

export function ErrorBanner({ message }: { message: string }) {
  return (
    <div
      role="alert"
      className="mb-4 px-3.5 py-2.5 rounded-md border border-red-500/40 bg-red-500/10 text-xs text-red-300"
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
    <div className="py-10 px-4 text-center border border-dashed border-[#232b3a] rounded-lg bg-[#0d1017]">
      <div className="text-sm font-medium text-[#e6ebf2]">{title}</div>
      <p className="text-xs text-[#93a0b4] mt-1 max-w-md mx-auto">
        {description}
      </p>
    </div>
  );
}
