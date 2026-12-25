# AEGISCHAIN — OmniChain Sentinel
**AI-Assisted Smart Contract Security Auditor & Real-Time Exploit Monitor**

AEGISCHAIN is an evidence-based, free-first smart contract security platform built with a **Rust (Axum + SQLx/SQLite)** backend and a **Next.js + TypeScript + TailwindCSS** Dark Obsidian security console.

## Core Principles
- **Zero Mandatory Paid Dependencies**: Uses embedded SQLite, native Rust static/semantic analyzers, free public Ethereum Sepolia RPCs (PublicNode primary + dRPC fallback), and optional local Ollama inference.
- **Deterministic First**: Full static, semantic, dependency, proxy/oracle, invariant, monitoring, forensics, and incident workflows operate deterministically even when no LLM is running.
- **Strict Verification Boundaries**: AI output is validated against actual source line bounds and is **never** allowed to mark findings as `VERIFIED`.
- **Human-in-the-Loop Response**: Incident containment and patch proposals require explicit human (`ADMIN`/`RESPONDER`) approval; autonomous on-chain signing or PR merging is disabled.

## Port Allocation (Verified Collision-Free)
| Service | Default Port | Env Var |
|---|---|---|
| Next.js Dashboard | `3100` | `FRONTEND_PORT` |
| Rust Axum API | `8100` | `API_PORT` |
| Local Anvil (optional) | `8545` | `ANVIL_PORT` |
| Ollama Local AI (optional) | `11434` | `OLLAMA_BASE_URL` |

## Quick Start (Windows PowerShell)
```powershell
.\scripts\aegis.ps1 setup
.\scripts\aegis.ps1 start
.\scripts\aegis.ps1 status
.\scripts\aegis.ps1 health-check
.\scripts\aegis.ps1 stop
```

## Quick Start (Linux / WSL)
```bash
./scripts/aegis.sh setup
./scripts/aegis.sh start
./scripts/aegis.sh health-check
./scripts/aegis.sh stop
```

## Testing
```powershell
cargo test --workspace
Set-Location apps/dashboard; npm run typecheck; npm run build
```
