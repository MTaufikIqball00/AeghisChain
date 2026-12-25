"use client";

import React, { useEffect, useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  Activity,
  AlertTriangle,
  Boxes,
  Cpu,
  FileCode2,
  FlaskConical,
  GitPullRequest,
  Layers,
  Menu,
  Network,
  PackageSearch,
  Plug,
  Radio,
  Settings,
  Shield,
  ShieldAlert,
  X,
} from "lucide-react";
import { apiFetch, getStoredToken, setStoredToken } from "@/lib/api";

const NAV_ITEMS = [
  { href: "/", label: "Overview", icon: Shield },
  { href: "/projects", label: "Projects", icon: Boxes },
  { href: "/audit", label: "Contract Audit", icon: FileCode2 },
  { href: "/findings", label: "Security Findings", icon: ShieldAlert },
  { href: "/simulations", label: "Exploit Simulation", icon: FlaskConical },
  { href: "/invariants", label: "Invariant Testing", icon: Layers },
  { href: "/dependencies", label: "Dependency Security", icon: PackageSearch },
  { href: "/proxies-oracles", label: "Proxy & Oracle", icon: Cpu },
  { href: "/monitor", label: "Live Blockchain", icon: Activity },
  { href: "/mempool", label: "Mempool Monitor", icon: Radio },
  { href: "/forensics", label: "On-Chain Forensics", icon: Network },
  { href: "/incidents", label: "Incident War Room", icon: AlertTriangle },
  { href: "/patches", label: "Patch & PR Review", icon: GitPullRequest },
  { href: "/integrations", label: "Integrations", icon: Plug },
  { href: "/settings", label: "System Health", icon: Settings },
];

interface UserProfile {
  id: string;
  email: string;
  display_name: string;
  role: string;
}

export function AppShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const [mobileOpen, setMobileOpen] = useState(false);
  const [user, setUser] = useState<UserProfile | null>(null);
  const [authModal, setAuthModal] = useState(false);
  const [authMode, setAuthMode] = useState<"login" | "register">("login");
  const [email, setEmail] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [authError, setAuthError] = useState<string | null>(null);
  const [authBusy, setAuthBusy] = useState(false);

  useEffect(() => {
    const token = getStoredToken();
    if (!token) return;
    apiFetch<{ user: UserProfile }>("/api/v1/auth/me")
      .then((res) => setUser(res.user))
      .catch(() => setStoredToken(null));
  }, []);

  async function handleAuthSubmit(e: React.FormEvent) {
    e.preventDefault();
    setAuthError(null);
    setAuthBusy(true);
    try {
      const endpoint =
        authMode === "register" ? "/api/v1/auth/register" : "/api/v1/auth/login";
      const payload =
        authMode === "register"
          ? { email, display_name: displayName, password }
          : { email, password };
      const res = await apiFetch<{ token: string; user: UserProfile }>(
        endpoint,
        {
          method: "POST",
          body: JSON.stringify(payload),
        }
      );
      setStoredToken(res.token);
      setUser(res.user);
      setAuthModal(false);
      setPassword("");
    } catch (err) {
      setAuthError(err instanceof Error ? err.message : "Authentication failed");
    } finally {
      setAuthBusy(false);
    }
  }

  function handleLogout() {
    setStoredToken(null);
    setUser(null);
  }

  return (
    <div className="min-h-screen flex bg-[#090b0f] text-[#e6ebf2]">
      <a
        href="#main-content"
        className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:px-3 focus:py-1.5 focus:rounded focus:bg-sky-500 focus:text-slate-950 focus:text-xs focus:font-semibold"
      >
        Skip to main content
      </a>
      {/* Desktop Sidebar */}
      <aside
        aria-label="Primary Navigation"
        className="hidden lg:flex lg:flex-col w-64 border-r border-[#232b3a] bg-[#0d1017] shrink-0"
      >
        <div className="h-14 px-4 flex items-center gap-2.5 border-b border-[#232b3a]">
          <Shield className="w-5 h-5 text-sky-400 shrink-0" />
          <div className="min-w-0">
            <div className="text-sm font-semibold tracking-wide text-[#e6ebf2] truncate">
              AEGISCHAIN
            </div>
            <div className="text-[11px] text-[#93a0b4] truncate">
              OmniChain Sentinel
            </div>
          </div>
        </div>
        <nav className="flex-1 overflow-y-auto py-3 px-2 space-y-0.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = pathname === item.href;
            return (
              <Link
                key={item.href}
                href={item.href}
                aria-current={active ? "page" : undefined}
                className={`flex items-center gap-2.5 px-3 py-2 rounded-md text-xs font-medium transition-colors ${
                  active
                    ? "bg-[#171d28] text-sky-400 border border-[#2b364a]"
                    : "text-[#93a0b4] hover:text-[#e6ebf2] hover:bg-[#131822]"
                }`}
              >
                <Icon className="w-4 h-4 shrink-0" />
                <span className="truncate">{item.label}</span>
              </Link>
            );
          })}
        </nav>
        <div className="p-3 border-t border-[#232b3a] text-[11px] text-[#93a0b4]">
          <div className="flex items-center justify-between">
            <span>Mode</span>
            <span className="text-emerald-400 font-mono">FREE-FIRST</span>
          </div>
          <div className="flex items-center justify-between mt-1">
            <span>Provenance</span>
            <span className="font-mono text-[#e6ebf2]">LIVE API</span>
          </div>
        </div>
      </aside>

      {/* Mobile Drawer */}
      {mobileOpen && (
        <div className="fixed inset-0 z-50 lg:hidden flex">
          <div className="w-64 bg-[#0d1017] border-r border-[#232b3a] flex flex-col">
            <div className="h-14 px-4 flex items-center justify-between border-b border-[#232b3a]">
              <span className="text-sm font-semibold">AEGISCHAIN</span>
              <button
                type="button"
                aria-label="Close navigation"
                onClick={() => setMobileOpen(false)}
                className="p-1 text-[#93a0b4] hover:text-white"
              >
                <X className="w-5 h-5" />
              </button>
            </div>
            <nav className="flex-1 overflow-y-auto py-3 px-2 space-y-0.5">
              {NAV_ITEMS.map((item) => {
                const Icon = item.icon;
                const active = pathname === item.href;
                return (
                  <Link
                    key={item.href}
                    href={item.href}
                    onClick={() => setMobileOpen(false)}
                    className={`flex items-center gap-2.5 px-3 py-2 rounded-md text-xs font-medium ${
                      active
                        ? "bg-[#171d28] text-sky-400"
                        : "text-[#93a0b4] hover:text-white"
                    }`}
                  >
                    <Icon className="w-4 h-4" />
                    <span>{item.label}</span>
                  </Link>
                );
              })}
            </nav>
          </div>
          <div
            className="flex-1 bg-black/60"
            onClick={() => setMobileOpen(false)}
          />
        </div>
      )}

      {/* Main Content */}
      <div className="flex-1 flex flex-col min-w-0">
        <header className="h-14 px-4 lg:px-6 border-b border-[#232b3a] bg-[#0d1017]/90 flex items-center justify-between gap-4 shrink-0">
          <div className="flex items-center gap-3 min-w-0">
            <button
              type="button"
              aria-label="Open navigation"
              onClick={() => setMobileOpen(true)}
              className="lg:hidden p-1.5 rounded border border-[#232b3a] text-[#93a0b4] hover:text-white"
            >
              <Menu className="w-4 h-4" />
            </button>
            <span className="text-xs font-mono text-[#93a0b4] truncate">
              SMART CONTRACT SECURITY AUDITOR &amp; EXPLOIT MONITOR
            </span>
          </div>

          <div className="flex items-center gap-3">
            {user ? (
              <div className="flex items-center gap-2.5">
                <div className="text-right hidden sm:block">
                  <div className="text-xs font-medium text-[#e6ebf2]">
                    {user.display_name}
                  </div>
                  <div className="text-[10px] font-mono text-sky-400">
                    {user.role}
                  </div>
                </div>
                <button
                  type="button"
                  onClick={handleLogout}
                  className="px-2.5 py-1 text-xs rounded border border-[#232b3a] bg-[#171d28] hover:bg-[#1e2636] text-[#e6ebf2]"
                >
                  Sign Out
                </button>
              </div>
            ) : (
              <button
                type="button"
                onClick={() => setAuthModal(true)}
                className="px-3 py-1.5 text-xs font-medium rounded bg-sky-500/15 text-sky-300 border border-sky-500/40 hover:bg-sky-500/25"
              >
                Sign In / Register
              </button>
            )}
          </div>
        </header>

        <main id="main-content" className="flex-1 p-4 lg:p-6 overflow-x-hidden">{children}</main>
      </div>

      {/* Auth Modal */}
      {authModal && (
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="auth-dialog-title"
          className="fixed inset-0 z-50 bg-black/70 flex items-center justify-center p-4"
        >
          <div className="w-full max-w-md rounded-lg border border-[#232b3a] bg-[#11151d] p-5">
            <div className="flex items-center justify-between mb-4">
              <h2
                id="auth-dialog-title"
                className="text-sm font-semibold text-[#e6ebf2]"
              >
                {authMode === "login"
                  ? "Sign In to AEGISCHAIN"
                  : "Register Auditor Account"}
              </h2>
              <button
                type="button"
                aria-label="Close dialog"
                onClick={() => setAuthModal(false)}
                className="text-[#93a0b4] hover:text-white"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <form onSubmit={handleAuthSubmit} className="space-y-3">
              {authMode === "register" && (
                <div>
                  <label className="block text-xs text-[#93a0b4] mb-1">
                    Display Name
                  </label>
                  <input
                    type="text"
                    required
                    value={displayName}
                    onChange={(e) => setDisplayName(e.target.value)}
                    placeholder="Lead Security Auditor"
                    className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a] text-[#e6ebf2] focus:outline-none focus:border-sky-400"
                  />
                </div>
              )}
              <div>
                <label className="block text-xs text-[#93a0b4] mb-1">
                  Email
                </label>
                <input
                  type="email"
                  required
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  placeholder="auditor@aegischain.local"
                  className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a] text-[#e6ebf2] focus:outline-none focus:border-sky-400"
                />
              </div>
              <div>
                <label className="block text-xs text-[#93a0b4] mb-1">
                  Password (min 8 chars)
                </label>
                <input
                  type="password"
                  required
                  minLength={8}
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  className="w-full px-3 py-2 text-xs rounded bg-[#090b0f] border border-[#232b3a] text-[#e6ebf2] focus:outline-none focus:border-sky-400"
                />
              </div>

              {authError && (
                <div className="text-xs text-red-400 bg-red-500/10 border border-red-500/30 rounded px-3 py-2">
                  {authError}
                </div>
              )}

              <button
                type="submit"
                disabled={authBusy}
                className="w-full py-2 text-xs font-medium rounded bg-sky-500 text-slate-950 hover:bg-sky-400 disabled:opacity-50"
              >
                {authBusy
                  ? "Authenticating..."
                  : authMode === "login"
                  ? "Sign In"
                  : "Create Account (First User = ADMIN)"}
              </button>
            </form>

            <div className="mt-4 pt-3 border-t border-[#232b3a] text-center">
              <button
                type="button"
                onClick={() => {
                  setAuthMode(authMode === "login" ? "register" : "login");
                  setAuthError(null);
                }}
                className="text-xs text-sky-400 hover:underline"
              >
                {authMode === "login"
                  ? "Need an account? Register"
                  : "Already registered? Sign In"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
