# AEGISCHAIN — OmniChain Sentinel
**Auditor Keamanan Smart Contract Berbantuan AI & Monitor Eksploitasi Real-Time**

AEGISCHAIN adalah platform keamanan smart contract berbasis bukti (*evidence-based*) dengan prinsip **free-first** (tanpa ketergantungan berbayar wajib). Backend utama dibangun menggunakan **Rust (Axum + SQLx/SQLite)** dan dashboard antarmuka menggunakan **Next.js + TypeScript + TailwindCSS v4** bertema *Dark Obsidian*.

---

## Deskripsi & Fitur Utama

1. **Audit Smart Contract Multi-Bahasa (Statis & Semantik)**
   - Mendukung kontrak **Solidity (EVM)** serta deteksi framework kontrak **Rust** (**Anchor**, **Solana Native**, dan **CosmWasm**).
   - Mendeteksi celah umum seperti *reentrancy* (pelanggaran CEI), otorisasi `tx.origin`, *delegatecall* berbahaya, *unchecked low-level call*, *access control* hilang, *unprotected initializer*, *stale oracle*, `selfdestruct`, dan *weak randomness*.
   - Pemetaan permukaan semantik: fungsi *privileged*, lokasi *external call*, dan perpindahan nilai/dana.

2. **Pemindaian Dependensi, Proxy & Oracle**
   - Pemindaian manifest `npm` (`package.json`) dan `Cargo` (`Cargo.toml`) untuk dependensi usang, tidak di-*pin*, atau berisiko.
   - Inspeksi slot penyimpanan **EIP-1967** (*implementation* & *admin*) secara langsung via RPC.
   - Pemeriksaan kesegaran data harga **Chainlink AggregatorV3** (`latestRoundData` & `decimals`).

3. **Analisis AI Opsional (Ollama Lokal)**
   - Terintegrasi secara opsional dengan **Ollama** lokal tanpa ketergantungan API berbayar.
   - Dilengkapi perlindungan *prompt injection* (`<UNTRUSTED_CONTRACT>`) dan validasi batas nomor baris sumber.
   - **AI tidak pernah diizinkan menandai temuan sebagai `VERIFIED`** (maksimal `NEEDS_REVIEW`). Jika Ollama tidak aktif, platform tetap berjalan penuh secara deterministik.

4. **Invariant Testing & Simulasi Eksploitasi Terisolasi**
   - Generator *candidate invariants* berbasis pola akuntansi dan kontrol akses kontrak.
   - Runner simulasi lokal **terisolasi dari jaringan** (*network-isolated*), tanpa akses RPC produksi maupun *private key*.

5. **Pemantauan Blockchain & Mempool (Ethereum Sepolia)**
   - Polling blok terkonfirmasi real-time melalui RPC gratis **PublicNode** (utama) dan **dRPC** (cadangan) dengan *transaction risk scoring* deterministik.
   - Pemantauan transaksi *pending* berlabel jelas `SHARED_NODE_PENDING_MEMPOOL` (tidak mengklaim visibilitas *global/private MEV mempool*).

6. **Forensik On-Chain & Hubungan Dompet**
   - Ekstraksi *edge* hubungan dompet/kontrak dari transaksi teramati ke SQLite lengkap dengan bukti (*evidence*) dan asal data (*provenance*).

7. **Incident War Room & Review Patch (Human-in-the-Loop)**
   - Pembuatan timeline insiden, rencana kontainmen, *unified diff* patch, dan kerangka *regression test*.
   - Seluruh aksi kontainmen dan persetujuan patch wajib melalui persetujuan manusia (`ADMIN` / `RESPONDER`).

8. **Dashboard Web 15 Halaman & Keamanan API**
   - Otentikasi **Argon2** + **JWT HS256**, kontrol akses berbasis peran (**RBAC**), *rate limiting*, batas *request body*, perlindungan *path traversal*, CORS ketat, dan *audit log*.

---

## Struktur Repositori

```text
AEGISCHAIN/
├── Cargo.toml                  # Workspace Rust (10 crate)
├── LICENSE                     # Lisensi Apache License 2.0 (Copyright 2026 MTaufikIqball00)
├── .env.example                # Template variabel lingkungan
├── apps/dashboard/             # Dashboard Next.js 15 + TypeScript + TailwindCSS v4 (15 halaman)
├── crates/
│   ├── core/                   # Model domain, role RBAC, config, error
│   ├── storage/                # Pool SQLx SQLite, migrasi, repository
│   ├── auth/                   # Argon2 hashing & JWT
│   ├── audit-engine/           # Analyzer statis/semantik, dependency, proxy & oracle
│   ├── ai-engine/              # Integrasi opsional Ollama + validator anti-halusinasi
│   ├── simulation-engine/      # Generator invariant & simulasi lokal terisolasi
│   ├── monitor-engine/         # Monitor blok/mempool Sepolia + risk scorer
│   ├── forensics-engine/       # Graph hubungan dompet & ringkasan klaster
│   ├── incident-engine/        # Workflow insiden, patch diff & regression test
│   └── api/                    # Server REST API Axum (/api/v1/*) & OpenAPI JSON
├── fixtures/contracts/         # Kontrak uji (vulnerable & secure)
├── infrastructure/docker/      # Referensi Dockerfile & docker-compose (untuk host Docker)
└── scripts/                    # Launcher Windows (aegis.ps1), Linux/WSL (aegis.sh), E2E test
```

---

## Alokasi Port Default

| Layanan | Port Default | Variabel Env |
|---|---|---|
| Dashboard Next.js | `3100` | `FRONTEND_PORT` |
| Rust Axum API | `8100` | `API_PORT` |
| Anvil Lokal (opsional) | `8545` | `ANVIL_PORT` |
| Ollama Lokal (opsional) | `11434` | `OLLAMA_BASE_URL` |

---

## Cara Menjalankan

### Windows (PowerShell)
```powershell
.\scripts\aegis.ps1 setup
.\scripts\aegis.ps1 start
.\scripts\aegis.ps1 status
.\scripts\aegis.ps1 health-check
.\scripts\aegis.ps1 stop
```

### Linux / WSL
```bash
./scripts/aegis.sh setup
./scripts/aegis.sh start
./scripts/aegis.sh health-check
./scripts/aegis.sh stop
```

---

## Pengujian

```powershell
# Unit & integration test Rust workspace
cargo test --workspace

# Typecheck & production build dashboard
Set-Location apps/dashboard
npm run typecheck
npm run build

# Uji End-to-End 10 langkah (saat backend berjalan)
.\scripts\verify-e2e.ps1
```

---

## Lisensi & Hak Cipta

Hak Cipta © 2026 **MTaufikIqball00**.

Proyek ini dilisensikan di bawah **[Apache License, Version 2.0](LICENSE)**. Anda bebas menggunakan, memodifikasi, dan mendistribusikan ulang kode ini (termasuk untuk keperluan komersial) dengan syarat menyertakan salinan lisensi Apache 2.0, mempertahankan pemberitahuan hak cipta `Copyright 2026 MTaufikIqball00`, serta mencantumkan catatan perubahan jika memodifikasi berkas. Perangkat lunak ini disediakan sebagaimana adanya (*"AS IS"*) tanpa jaminan apa pun.
