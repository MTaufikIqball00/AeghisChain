"use client";

import React, { useEffect, useState } from "react";
import { apiFetch } from "@/lib/api";
import { Card, ErrorBanner, PageHeader, StatusBadge } from "@/components/UiKit";

interface Provider {
  name: string;
  category: string;
  endpoint: string;
  free_availability: string;
  limitations: string;
  tested: boolean;
}

export default function IntegrationsPage() {
  const [providers, setProviders] = useState<Provider[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    apiFetch<{ providers: Provider[] }>("/api/v1/integrations")
      .then((res) => setProviders(res.providers))
      .catch((e) => setError(e instanceof Error ? e.message : "Failed to load integrations"));
  }, []);

  return (
    <div>
      <PageHeader
        title="Free-First Integration Management"
        subtitle="Every external provider is documented with its verified free availability, limitations, and live test status."
        provenance="ZERO MANDATORY PAID APIS"
      />
      {error && <ErrorBanner message={error} />}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {providers.map((p) => (
          <Card key={p.name}>
            <div className="flex items-center justify-between gap-2 mb-2">
              <div className="text-xs font-semibold text-[#e6ebf2]">{p.name}</div>
              <StatusBadge status={p.tested ? "VERIFIED" : "UNVERIFIED"} />
            </div>
            <div className="text-[11px] font-mono text-sky-300 mb-1">{p.category}</div>
            <div className="text-[11px] font-mono text-[#93a0b4] break-all mb-2">{p.endpoint}</div>
            <div className="text-xs text-emerald-300/90 mb-1">{p.free_availability}</div>
            <p className="text-xs text-[#93a0b4]">{p.limitations}</p>
          </Card>
        ))}
      </div>
    </div>
  );
}
