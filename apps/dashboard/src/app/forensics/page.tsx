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
  StatusBadge,
} from "@/components/UiKit";
import { useToast } from "@/components/ToastProvider";

interface GraphNode {
  id: string;
  short_label: string;
  degree: number;
  in_degree: number;
  out_degree: number;
  node_type: string;
}

interface GraphEdge {
  id: string;
  source: string;
  target: string;
  relation_type: string;
  confidence_label: string;
  evidence: string;
  provenance: string;
}

export default function ForensicsPage() {
  const { toast } = useToast();
  const [nodes, setNodes] = useState<GraphNode[]>([]);
  const [edges, setEdges] = useState<GraphEdge[]>([]);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  async function load() {
    try {
      const res = await apiFetch<{
        nodes: GraphNode[];
        edges: GraphEdge[];
      }>("/api/v1/forensics/graph");
      setNodes(res.nodes || []);
      setEdges(res.edges || []);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load forensics graph");
    }
  }

  useEffect(() => {
    load();
  }, []);

  async function derive() {
    setError(null);
    setBusy(true);
    try {
      const res = await apiFetch<{ derived_count: number }>("/api/v1/forensics/derive", {
        method: "POST",
      });
      toast({
        title: "Forensics graph updated",
        description: `${res.derived_count} observed edges derived`,
        variant: "success",
      });
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to derive relationships");
    } finally {
      setBusy(false);
    }
  }

  // Deterministic circular radial layout for SVG nodes
  const positions = useMemo(() => {
    const map = new Map<string, { x: number; y: number }>();
    const cx = 320;
    const cy = 180;
    const rx = 240;
    const ry = 135;
    nodes.forEach((n, idx) => {
      const angle = (2 * Math.PI * idx) / Math.max(nodes.length, 1) - Math.PI / 2;
      map.set(n.id, {
        x: cx + rx * Math.cos(angle),
        y: cy + ry * Math.sin(angle),
      });
    });
    return map;
  }, [nodes]);

  const selectedNode = useMemo(
    () => nodes.find((n) => n.id === selectedNodeId) || null,
    [nodes, selectedNodeId]
  );

  const filteredEdges = useMemo(() => {
    const q = query.trim().toLowerCase();
    return edges.filter((e) => {
      if (selectedNodeId && e.source !== selectedNodeId && e.target !== selectedNodeId) {
        return false;
      }
      if (!q) return true;
      return (
        e.source.includes(q) ||
        e.target.includes(q) ||
        e.relation_type.toLowerCase().includes(q)
      );
    });
  }, [edges, selectedNodeId, query]);

  return (
    <div>
      <PageHeader
        title="On-Chain Forensics & Wallet Graph"
        subtitle="Interactive visualization of observed wallet/contract relationships stored in SQLite. Proximity does not imply malicious intent."
        provenance={`${nodes.length} NODES · ${edges.length} EDGES`}
        action={
          <button
            type="button"
            disabled={busy}
            onClick={derive}
            className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50 transition-colors"
          >
            {busy ? "Deriving..." : "Derive From Observed Txs"}
          </button>
        }
      />
      {error && <ErrorBanner message={error} />}

      {nodes.length > 0 && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-4 mb-4">
          <Card
            title="Interactive Relationship Graph (Click a node to inspect)"
            className="lg:col-span-2"
            action={
              selectedNodeId && (
                <button
                  type="button"
                  onClick={() => setSelectedNodeId(null)}
                  className="text-[11px] font-mono text-sky-400 hover:underline"
                >
                  Clear Selection
                </button>
              )
            }
          >
            <div className="rounded-md bg-[#090b0f] border border-[#232b3a] overflow-hidden">
              <svg
                viewBox="0 0 640 360"
                className="w-full h-[320px] select-none"
                role="img"
                aria-label="Observed on-chain wallet relationship graph"
              >
                {edges.map((e) => {
                  const p1 = positions.get(e.source);
                  const p2 = positions.get(e.target);
                  if (!p1 || !p2) return null;
                  const highlighted =
                    !selectedNodeId ||
                    e.source === selectedNodeId ||
                    e.target === selectedNodeId;
                  const stroke =
                    e.relation_type === "FUNDING_OR_VALUE_TRANSFER"
                      ? "#f59e0b"
                      : "#38bdf8";
                  return (
                    <line
                      key={e.id}
                      x1={p1.x}
                      y1={p1.y}
                      x2={p2.x}
                      y2={p2.y}
                      stroke={stroke}
                      strokeOpacity={highlighted ? 0.65 : 0.12}
                      strokeWidth={highlighted ? 1.5 : 1}
                    />
                  );
                })}
                {nodes.map((n) => {
                  const p = positions.get(n.id);
                  if (!p) return null;
                  const isSel = n.id === selectedNodeId;
                  const r = Math.min(12, 5 + n.degree * 1.4);
                  return (
                    <g
                      key={n.id}
                      onClick={() => setSelectedNodeId(isSel ? null : n.id)}
                      className="cursor-pointer"
                    >
                      <circle
                        cx={p.x}
                        cy={p.y}
                        r={r}
                        fill={isSel ? "#38bdf8" : "#171d28"}
                        stroke={isSel ? "#e6ebf2" : "#38bdf8"}
                        strokeWidth={isSel ? 2 : 1.2}
                      />
                      <text
                        x={p.x}
                        y={p.y - r - 4}
                        textAnchor="middle"
                        fill="#93a0b4"
                        fontSize="8.5"
                        fontFamily="monospace"
                      >
                        {n.short_label}
                      </text>
                    </g>
                  );
                })}
              </svg>
            </div>
            <div className="mt-2 flex flex-wrap gap-4 text-[10px] font-mono text-[#93a0b4]">
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2.5 h-0.5 bg-amber-400 inline-block" /> Value / Funding Transfer
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2.5 h-0.5 bg-sky-400 inline-block" /> Contract Interaction
              </span>
            </div>
          </Card>

          <Card title="Node Inspector">
            {selectedNode ? (
              <div className="space-y-2.5 text-xs font-mono">
                <div className="flex items-center justify-between gap-2">
                  <StatusBadge status={selectedNode.node_type} />
                  <CopyButton text={selectedNode.id} label="Copy Addr" />
                </div>
                <div className="p-2 rounded bg-[#090b0f] border border-[#232b3a] break-all text-sky-300 text-[11px]">
                  {selectedNode.id}
                </div>
                <div className="grid grid-cols-3 gap-2 text-center">
                  <div className="p-2 rounded bg-[#0d1017] border border-[#232b3a]">
                    <div className="text-[10px] text-[#93a0b4]">Degree</div>
                    <div className="text-sm font-semibold">{selectedNode.degree}</div>
                  </div>
                  <div className="p-2 rounded bg-[#0d1017] border border-[#232b3a]">
                    <div className="text-[10px] text-[#93a0b4]">In</div>
                    <div className="text-sm font-semibold">{selectedNode.in_degree}</div>
                  </div>
                  <div className="p-2 rounded bg-[#0d1017] border border-[#232b3a]">
                    <div className="text-[10px] text-[#93a0b4]">Out</div>
                    <div className="text-sm font-semibold">{selectedNode.out_degree}</div>
                  </div>
                </div>
                <p className="text-[11px] font-sans text-[#93a0b4]">
                  Showing {filteredEdges.length} connected edge(s) in the table below.
                </p>
              </div>
            ) : (
              <p className="text-xs text-[#93a0b4]">
                Click any node in the graph to inspect its full address, degree metrics, and filter connected edges.
              </p>
            )}
          </Card>
        </div>
      )}

      <Card
        title={`Observed Relationship Edges (${filteredEdges.length})`}
        action={
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-[#93a0b4] absolute left-2.5 top-2" />
            <input
              aria-label="Filter forensic edges"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Filter address..."
              className="pl-8 pr-3 py-1.5 text-xs rounded bg-[#090b0f] border border-[#232b3a] w-48"
            />
          </div>
        }
      >
        {filteredEdges.length === 0 ? (
          <EmptyState
            title="No forensic edges found"
            description="Poll live blocks in Live Blockchain Monitor, then click Derive From Observed Txs."
          />
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-left text-xs font-mono">
              <thead className="border-b border-[#232b3a] text-[#93a0b4]">
                <tr>
                  <th className="py-2 pr-3">Source → Target</th>
                  <th className="py-2 pr-3">Relation</th>
                  <th className="py-2 pr-3">Label</th>
                  <th className="py-2">Evidence</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[#232b3a]">
                {filteredEdges.map((r) => (
                  <tr key={r.id} className="hover:bg-[#141a24] transition-colors">
                    <td className="py-2 pr-3 text-[#e6ebf2]">
                      {r.source.slice(0, 10)} → {r.target.slice(0, 10)}
                    </td>
                    <td className="py-2 pr-3 text-sky-300">{r.relation_type}</td>
                    <td className="py-2 pr-3"><StatusBadge status={r.confidence_label} /></td>
                    <td className="py-2 text-[11px] text-[#93a0b4]">{r.evidence}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>
    </div>
  );
}
