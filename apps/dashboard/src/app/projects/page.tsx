"use client";

import React, { useEffect, useMemo, useState } from "react";
import { Search, Trash2 } from "lucide-react";
import { apiFetch } from "@/lib/api";
import {
  Card,
  EmptyState,
  ErrorBanner,
  PageHeader,
  SkeletonCard,
} from "@/components/UiKit";
import { useToast } from "@/components/ToastProvider";

interface Project {
  id: string;
  name: string;
  description: string;
  network: string;
  repository_url?: string | null;
  created_at: string;
}

export default function ProjectsPage() {
  const { toast } = useToast();
  const [projects, setProjects] = useState<Project[]>([]);
  const [query, setQuery] = useState("");
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [network, setNetwork] = useState("ethereum-sepolia");
  const [repoUrl, setRepoUrl] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);

  async function load() {
    setLoading(true);
    try {
      const res = await apiFetch<{ items: Project[] }>("/api/v1/projects");
      setProjects(res.items);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load projects");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    load();
  }, []);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return projects;
    return projects.filter(
      (p) =>
        p.name.toLowerCase().includes(q) ||
        p.network.toLowerCase().includes(q) ||
        p.description.toLowerCase().includes(q)
    );
  }, [projects, query]);

  async function handleCreate(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    setBusy(true);
    try {
      await apiFetch("/api/v1/projects", {
        method: "POST",
        body: JSON.stringify({
          name,
          description,
          network,
          repository_url: repoUrl || null,
        }),
      });
      toast({ title: "Project created", description: name, variant: "success" });
      setName("");
      setDescription("");
      setRepoUrl("");
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to create project (sign in first)");
    } finally {
      setBusy(false);
    }
  }

  async function handleDelete(p: Project) {
    setError(null);
    try {
      await apiFetch(`/api/v1/projects/${p.id}`, { method: "DELETE" });
      toast({ title: "Project deleted", description: p.name, variant: "info" });
      await load();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to delete project");
    }
  }

  return (
    <div>
      <PageHeader
        title="Smart Contract Projects"
        subtitle="Register protocol repositories and target networks for multi-layer auditing."
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <Card title="Create Project">
          <form onSubmit={handleCreate} className="space-y-3">
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Project Name</label>
              <input
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Treasury Vault v2"
                className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Target Network</label>
              <input
                value={network}
                onChange={(e) => setNetwork(e.target.value)}
                className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a] font-mono"
              />
            </div>
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Repository URL (optional)</label>
              <input
                value={repoUrl}
                onChange={(e) => setRepoUrl(e.target.value)}
                placeholder="https://github.com/org/protocol"
                className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <div>
              <label className="block text-xs text-[#93a0b4] mb-1">Description</label>
              <textarea
                rows={3}
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a]"
              />
            </div>
            <button
              type="submit"
              disabled={busy}
              className="w-full py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50 transition-colors"
            >
              {busy ? "Creating..." : "Register Project"}
            </button>
          </form>
        </Card>

        <Card
          title={`Registered Projects (${filtered.length})`}
          className="lg:col-span-2"
          action={
            <div className="relative">
              <Search className="w-3.5 h-3.5 text-[#93a0b4] absolute left-2.5 top-2" />
              <input
                aria-label="Search projects"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Filter projects..."
                className="pl-8 pr-3 py-1.5 text-xs rounded bg-[#090b0f] border border-[#232b3a] w-44"
              />
            </div>
          }
        >
          {loading ? (
            <SkeletonCard lines={4} />
          ) : filtered.length === 0 ? (
            <EmptyState
              title="No projects found"
              description="Sign in and create your first smart contract project to begin auditing."
            />
          ) : (
            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs">
                <thead className="border-b border-[#232b3a] text-[#93a0b4]">
                  <tr>
                    <th className="py-2 pr-3">Name</th>
                    <th className="py-2 pr-3">Network</th>
                    <th className="py-2 pr-3">Created</th>
                    <th className="py-2 text-right">Actions</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-[#232b3a]">
                  {filtered.map((p) => (
                    <tr key={p.id} className="hover:bg-[#141a24] transition-colors">
                      <td className="py-2.5 pr-3">
                        <div className="font-medium text-[#e6ebf2]">{p.name}</div>
                        <div className="text-[11px] text-[#93a0b4]">{p.description}</div>
                      </td>
                      <td className="py-2.5 pr-3 font-mono text-sky-300">{p.network}</td>
                      <td className="py-2.5 pr-3 text-[#93a0b4]">
                        {new Date(p.created_at).toLocaleDateString()}
                      </td>
                      <td className="py-2.5 text-right">
                        <button
                          type="button"
                          aria-label={`Delete ${p.name}`}
                          onClick={() => handleDelete(p)}
                          className="p-1.5 rounded border border-[#232b3a] text-[#93a0b4] hover:text-red-400 hover:border-red-500/40 transition-colors"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </Card>
      </div>
    </div>
  );
}
