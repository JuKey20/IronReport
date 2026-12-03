# Implementation Plan: IronReport Engine (Laravel for Rust Edition)

## Overview

**IronReport Engine** adalah layanan *high-performance headless reporting & PDF rendering* berbasis Rust + **Typst** yang dibangun di atas kerangka kerja **Laravel for Rust** (`laravel-rust 0.1`, Rust Edition 2024). Layanan ini mengadopsi pola **Dual-Mode Serving**:

1. **Synchronous High-Speed HTTP API (`POST /api/v1/render/pdf`)**: menerima payload JSON tervalidasi, menyuntikkan data ke template Typst ter-sandbox, merender secara CPU-isolated via `rayon` / `spawn_blocking`, dan mengembalikan binary stream `application/pdf` (target $\le 80\text{ ms}$ untuk 1–5 halaman, RSS $\le 50\text{ MB}$).
2. **Asynchronous Bulk Document Generator**: mendukung pengiriman batch baik via HTTP API maupun **Redis Streams (`report:jobs`)**, memproses ribuan dokumen secara paralel dengan `rayon`, mengunggah hasil satuan atau bundle `.zip` ke S3/MinIO (`laravel::storage`), melaporkan progres realtime ke Redis Hash (`report:progress:{batch_id}`), serta mengirim callback webhook via `laravel::client`.

Seluruh implementasi mengikuti disiplin **Laravel for Rust** dan wajib merujuk pada skill yang terpasang serta dokumentasi bawaan `laravel-rust` sebelum menulis kode.

---

## Architecture Decisions & Alignment (PRD ↔ Laravel for Rust)

| Komponen PRD | Implementasi Idiomatik Laravel for Rust | Alasan |
|---|---|---|
| Axum HTTP Server (`src/server/`) | `src/routes/api.rs` + `src/http/handlers/` (resource-oriented) | Memanfaatkan router, middleware, error handling, dan `Valid<T>` bawaan `laravel-rust`. Tidak memakai extractor Axum mentah (`Json<T>`, `Query<T>`). |
| Env Config (`src/config.rs`) | `src/config/iron_report.rs` dengan `#[derive(Section)]` | Konsisten dengan pola konfigurasi `laravel-rust`; tidak membaca `std::env` secara tersebar di handler. |
| Typst Wrapper & Font Cache (`src/engine/`) | `src/services/engine/` (`font_cache.rs`, `template_store.rs`, `world.rs`, `renderer.rs`) | Memisahkan engine rendering sebagai container service yang bersih, pre-cached via `OnceLock`/`Arc`, dan mudah di-swap saat testing. |
| Domain Orchestration | `src/actions/reports/` (`render_pdf.rs`, `process_batch.rs`, `deliver_webhook.rs`) | Menjaga handler dan job tetap tipis (*lean*), reusable di HTTP, Queue Job, dan Console Command. |
| Async Bulk Queue (`src/worker/`) | `src/jobs/compile_report_batch.rs` (`#[job]`) + `src/console/consume_report_stream.rs` (`#[command]`) | Mendukung kedua jalur: Laravel Queue Job untuk durabilitas & retry, serta CLI consumer `XREADGROUP` untuk payload `XADD report:jobs` dari aplikasi eksternal. |
| Storage & Webhook (`src/storage/`) | Fitur `s3` di `laravel-rust` (`laravel::storage`) + `src/services/archive.rs` (`async-zip`) + `laravel::client` | Memungkinkan faking penuh (`storage::fake()`, `client::fake()`, `queue::fake()`) di feature test tanpa dependensi S3/HTTP nyata. |
| Observability (`src/telemetry/`) | `tracing` JSON + `metrics-exporter-prometheus` di `src/http/handlers/metrics.rs` + health route `/up` | Terintegrasi langsung dengan runtime `laravel-rust` dan memenuhi kebutuhan Prometheus `/metrics` & structured logging PRD. |
| Change Tracking (User Requirement) | `tasks/changelog.md` + `tasks/todo.md` | Setiap task/fitur/perubahan wajib dicatat (ringkasan, skill yang dipakai, file berubah, hasil verifikasi) sebelum task dinyatakan selesai. |

---

## Mandatory Skill & Change-Logging Governance

Setiap task **WAJIB** mengikuti aturan berikut sebelum, selama, dan sesudah implementasi:

1. **Konsultasi Skill & Docs Sebelum Coding**: Baca `SKILL.md` yang tercantum di tiap task dan cek dokumentasi `laravel-rust` yang relevan (via `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` atau path crate di Cargo cache).
2. **Definition of Done (DoD) per Task**:
   - Semua *Acceptance Criteria* terpenuhi.
   - Tes terkait lulus (`cargo test <filter>`).
   - Linting & formatting bersih (`cargo clippy --all-targets`, `cargo fmt --check`).
   - Checklist di `tasks/todo.md` diperbarui.
   - Entri perubahan baru dicatat di `tasks/changelog.md`.

---

## Dependency Graph

```
[Phase 1: Foundation & Config]
  Task 1: Config Section, Dependencies & Assets Setup
    │
    ▼
  Task 2: In-Memory Font Cache & Hermetic Template Store
    │
    ▼
  Task 3: Typst World, PDF Compiler & Rayon ThreadPool Isolation
    │
    ├──────────────────────────────────────────┐
    ▼                                          ▼
[Phase 2: Sync Rendering & Templates]     [Phase 4: Async Bulk & Storage]
  Task 4: Modular Typst Templates           Task 8: ReportBatch Model & Migration
    │                                         │
    ▼                                         ▼
  Task 5: Sync Endpoint POST /api/v1/render/pdf   Task 9: In-Memory ZIP & S3 Upload
    │                                         │
    ▼                                         ▼
[Phase 3: Compliance & Dynamic Assets]      Task 10: Parallel Batch Job & Redis Progress
  Task 6: PDF/A-2b/3b & Metadata Fingerprint  │
    │                                         ▼
    ▼                                       Task 11: Webhook Delivery & Redis Stream Consumer
  Task 7: Dynamic Asset Resolver (Base64/URL) │
                                              ▼
                                          [Phase 5: Observability, Hardening & Packaging]
                                            Task 12: Tracing JSON, Prometheus /metrics & Health
                                            Task 13: Security Hardening, Concurrency & Benchmarks
                                            Task 14: Distroless/Slim Dockerfile & Final Verification
```

---

## Detailed Task Breakdown

### Phase 1: Foundation & Core Typst Engine

#### Task 1: Configure IronReport Settings, Dependencies & Base Asset Layout
**Description:** Menambahkan crate inti yang dibutuhkan untuk engine Typst & concurrency (`typst`, `typst-pdf`, `rayon`, `regex`, `sha2`, `uuid`, `async-zip`, `metrics`, `metrics-exporter-prometheus`, serta fitur `s3` pada `laravel-rust`) ke `Cargo.toml`, membuat konfigurasi terstruktur `src/config/iron_report.rs` (`#[derive(Section)]`), memperbarui `.env.example`, dan menyiapkan folder `assets/fonts/`, `assets/branding/`, serta `templates/components/`.

**Required Skills:** `writing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `Cargo.toml` memuat dependensi inti (kompatibel dengan Rust Edition 2024 & `laravel-rust 0.1`) dan tetap mempertahankan `[lib] name = "app"`.
- [ ] `src/config/iron_report.rs` mendefinisikan struct `IronReport` dengan `#[derive(Section)]` (path template, path font, max payload bytes default 10 MB, jumlah thread Rayon, nama Redis stream, default S3 disk).
- [ ] `.env.example` terdokumentasi dengan seluruh variabel `IRONREPORT_*`.
- [ ] Struktur direktori `assets/fonts/`, `assets/branding/`, dan `templates/components/` tersedia beserta font dasar (atau placeholder yang terdokumentasi jelas jika binary font perlu diunduh).

**Verification:**
- [ ] Build succeeds: `cargo check --all-targets`
- [ ] Existing tests pass: `cargo test`
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** None  
**Files likely touched:** `Cargo.toml`, `src/config/mod.rs`, `src/config/iron_report.rs`, `.env.example`  
**Estimated scope:** Medium (4 files)

---

#### Task 2: Implement In-Memory Font Cache & Hermetic Template Store
**Description:** Membangun `FontCache` yang memuat seluruh file TTF/OTF dari `assets/fonts/` satu kali saat startup ke dalam `OnceLock` / `Arc`, serta `TemplateStore` yang menyediakan akses read-only ter-sandbox khusus folder `templates/` dengan validasi ketat `template_id` (`^[a-z0-9_-]+$`) untuk mencegah *directory traversal*.

**Required Skills:** `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `FontCache` memuat font sekali ke memori (zero disk I/O per render) dan mengembalikan daftar `Font` + `FontBook` Typst yang dapat di-share lintas thread.
- [ ] `TemplateStore` menolak `template_id` tidak valid (mis. `../etc/passwd`, `/abs/path`, `foo/bar`, string kosong) dengan error domain yang jelas.
- [ ] `TemplateStore` hanya mengizinkan pembacaan file di dalam root `templates/` dan `assets/branding/` (canonical path check / sandboxed virtual path).

**Verification:**
- [ ] Unit/feature tests pass: `cargo test template_store` & `cargo test font_cache`
- [ ] `cargo clippy --all-targets` bersih tanpa warning
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 1  
**Files likely touched:** `src/services/mod.rs`, `src/services/engine/mod.rs`, `src/services/engine/font_cache.rs`, `src/services/engine/template_store.rs`, `tests/engine_sandbox.rs`  
**Estimated scope:** Medium (5 files)

---

#### Task 3: Implement Typst `World` Trait & Rayon-Isolated PDF Renderer
**Description:** Mengimplementasikan trait `typst::World` pada `IronReportWorld` yang menyuntikkan payload JSON sebagai virtual file (`sys.inputs` atau virtual `/data.json`) serta menggunakan `FontCache` & `TemplateStore`. Membungkus kompilasi Typst dan ekspor `typst_pdf::pdf` ke dalam `PdfRenderer` yang menjalankan kerja CPU-bound pada `rayon::ThreadPool` terpisah via `tokio::sync::oneshot` agar event loop Tokio tidak terblokir.

**Required Skills:** `writing-laravel-rust-apps`, `performance-optimization`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `IronReportWorld` mengompilasi template `.typ` dengan input JSON secara deterministik (input identik menghasilkan byte PDF yang konsisten).
- [ ] `PdfRenderer::render` mengeksekusi kompilasi di `rayon::ThreadPool` (bukan di Tokio worker thread) dan mengembalikan `RenderOutput { bytes, page_count, duration_ms }`.
- [ ] Error kompilasi Typst (syntax/data missing) dipetakan ke error domain terstruktur (bukan panic).

**Verification:**
- [ ] Tests pass: `cargo test pdf_renderer`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 2  
**Files likely touched:** `src/services/engine/world.rs`, `src/services/engine/renderer.rs`, `src/services/engine/error.rs`, `src/lib.rs`, `tests/pdf_renderer.rs`  
**Estimated scope:** Medium (5 files)

---

### Checkpoint 1: Foundation & Core Engine (After Tasks 1–3)
- [ ] `cargo test` seluruhnya hijau
- [ ] `cargo clippy --all-targets` dan `cargo fmt --check` lulus
- [ ] Engine mampu merender minimal 1 dokumen `.typ` sederhana ke byte PDF valid (`%PDF-`) secara terisolasi di Rayon
- [ ] `tasks/changelog.md` dan `tasks/todo.md` mutakhir
- [ ] Review dengan user sebelum masuk ke Phase 2

---

### Phase 2: Modular Templates & Synchronous HTTP API

#### Task 4: Create Modular Typst Templates (`components`, `invoice_standard`, `audit_lha_summary`)
**Description:** Membuat komponen template Typst modular (`header.typ`, `footer.typ` dengan dynamic page counter "Halaman X dari Y", `tables.typ` untuk multi-page table flow, watermark confidential) serta dua template produksi sesuai PRD: `audit_lha_summary.typ` dan `invoice_standard.typ`, termasuk dukungan layout options (`paper_size`, `orientation`, `margin`) dan SVG branding.

**Required Skills:** `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `templates/components/{header,footer,tables}.typ` mendukung multi-page table repeat header dan dynamic page counter.
- [ ] `templates/audit_lha_summary.typ` merender penuh payload contoh pada PRD §5.1 (metadata, tim audit, ringkasan eksekutif, daftar temuan, format rupiah/tanggal, watermark confidential).
- [ ] `templates/invoice_standard.typ` merender payload invoice pada PRD §5.2.
- [ ] Kedua template lolos kompilasi menjadi PDF valid dalam tes otomatis.

**Verification:**
- [ ] Tests pass: `cargo test template_compile`
- [ ] Manual check: buka 1 sample PDF hasil test untuk verifikasi visual layout & halaman
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 3  
**Files likely touched:** `templates/components/header.typ`, `templates/components/footer.typ`, `templates/components/tables.typ`, `templates/audit_lha_summary.typ`, `templates/invoice_standard.typ`, `tests/template_compile.rs`  
**Estimated scope:** Medium (6 files — template assets + 1 test)

---

#### Task 5: Build Synchronous Rendering Endpoint (`POST /api/v1/render/pdf`)
**Description:** Membuat action `src/actions/reports/render_pdf.rs`, handler resource-oriented `src/http/handlers/pdf_renders.rs` (`store`), dan mendaftarkan route `POST /v1/render/pdf` pada `src/routes/api.rs`. Request body divalidasi dengan `#[laravel::input]` (`Valid<RenderPdfInput>`) sesuai kontrak PRD §5.1, dengan batas payload 10 MB dan response biner `Content-Type: application/pdf` serta header metadata (`X-IronReport-Pages`, `X-IronReport-Duration-Ms`).

**Required Skills:** `writing-laravel-rust-apps`, `validation-and-input`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `POST /api/v1/render/pdf` dengan payload valid mengembalikan `200 OK`, `Content-Type: application/pdf`, dan body diawali `%PDF-`.
- [ ] `template_id` tidak valid (regex gagal) mengembalikan `422 Unprocessable Entity` dengan validation error pada field `template_id`.
- [ ] `template_id` tidak ditemukan mengembalikan `404 Not Found`.
- [ ] Request melebihi batas 10 MB ditolak dengan `413 Payload Too Large`.
- [ ] Menggunakan `Valid<T>` (`#[laravel::input]`) — bukan extractor Axum mentah.

**Verification:**
- [ ] Feature tests pass: `cargo test pdf_renders`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 3, Task 4  
**Files likely touched:** `src/actions/mod.rs`, `src/actions/reports/mod.rs`, `src/actions/reports/render_pdf.rs`, `src/http/handlers/pdf_renders.rs`, `src/routes/api.rs`, `tests/pdf_renders.rs`  
**Estimated scope:** Medium (5–6 files)

---

### Checkpoint 2: Synchronous API End-to-End (After Tasks 4–5)
- [ ] `POST /api/v1/render/pdf` bekerja end-to-end dengan payload PRD §5.1 (`audit_lha_summary`)
- [ ] Latency render 1–5 halaman terukur di bawah target ($\le 80\text{ ms}$ pada release/warm cache)
- [ ] Semua boundary tests (valid, invalid input, missing template, oversized payload) lulus
- [ ] `tasks/changelog.md` dan `tasks/todo.md` mutakhir

---

### Phase 3: PDF/A Compliance, Metadata & Dynamic Assets

#### Task 6: Implement PDF/A-2b/3b Compliance & Document Metadata/Fingerprint Injection
**Description:** Menambahkan dukungan standar arsip **PDF/A-2b** (dan konfigurasi opsional PDF/A-3b) pada `typst-pdf`, injeksi metadata (`title`, `author`, `CreationDate` via `laravel::now()`), serta generasi fingerprint **UUIDv7 / SHA-256** yang disematkan pada metadata dokumen dan response header `X-IronReport-Fingerprint`.

**Required Skills:** `writing-laravel-rust-apps`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] Output PDF menyertakan metadata `Title`, `Author`, dan `CreationDate` (diambil via `laravel::now()` agar deterministik saat diuji dengan `app.freeze_time()`).
- [ ] Fingerprint SHA-256 + UUIDv7 dihasilkan secara konsisten dan dikembalikan di header `X-IronReport-Fingerprint`.
- [ ] Opsi PDF/A (`pdf_standard: "pdf-a-2b" | "pdf-a-3b"`) diteruskan ke `typst_pdf::PdfOptions` dan tervalidasi di `RenderPdfInput`.

**Verification:**
- [ ] Tests pass: `cargo test pdf_metadata`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 5  
**Files likely touched:** `src/services/engine/renderer.rs`, `src/actions/reports/render_pdf.rs`, `src/http/handlers/pdf_renders.rs`, `tests/pdf_metadata.rs`  
**Estimated scope:** Small (4 files)

---

#### Task 7: Implement Dynamic Asset Resolver (Base64 & Async URL Fetch with SSRF Guard)
**Description:** Membangun `src/services/assets.rs` untuk memproses aset dinamis (logo perusahaan, tanda tangan digital) yang dikirim dalam payload sebagai string Base64 atau URL eksternal (diambil asinkron via `laravel::client` dengan validasi allowlist/SSRF, timeout ketat, dan batas ukuran) sebelum disuntikkan sebagai virtual file ke `IronReportWorld`.

**Required Skills:** `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] Aset Base64 (PNG/JPEG/SVG) didekode, divalidasi ukuran/mime-nya, dan dapat dirender di dalam template Typst.
- [ ] Aset URL diambil via `laravel::client` dengan timeout & batas ukuran serta menolak host loopback/private IP (anti-SSRF).
- [ ] Diuji menggunakan `client::fake()` tanpa panggilan jaringan nyata.

**Verification:**
- [ ] Tests pass: `cargo test dynamic_assets`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 5  
**Files likely touched:** `src/services/assets.rs`, `src/services/engine/world.rs`, `src/actions/reports/render_pdf.rs`, `tests/dynamic_assets.rs`  
**Estimated scope:** Medium (4 files)

---

### Checkpoint 3: Feature-Complete Sync Engine (After Tasks 6–7)
- [ ] PDF/A, metadata, fingerprint, dan aset dinamis (Base64 + URL) berfungsi dan teruji
- [ ] Semua tests hijau & `cargo clippy --all-targets` bersih
- [ ] `tasks/changelog.md` dan `tasks/todo.md` mutakhir

---

### Phase 4: Asynchronous Bulk Generator, Storage & Redis Streams

#### Task 8: Create `ReportBatch` Model, Migration & Batch Submission API
**Description:** Membuat migration forward-only untuk tabel `report_batches` (melacak `batch_id`, `organization_id`, `template_id`, `status`, `total_items`, `completed_items`, `output_path`, `error_message`, timestamps), model `src/models/report_batch.rs` (beserta enum status, policy, dan factory dalam satu file), serta endpoint `POST /api/v1/render/batches` & `GET /api/v1/render/batches/{batch}` pada `src/http/handlers/report_batches.rs`.

**Required Skills:** `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] Migration `database/migrations/*_create_report_batches_table.rs` berjalan bersih dan forward-only.
- [ ] `src/models/report_batch.rs` berisi `#[model]`, status enum, policy, dan factory dalam satu file.
- [ ] `POST /api/v1/render/batches` memvalidasi payload batch PRD §5.2, menyimpan record `ReportBatch`, mendispatch job `CompileReportBatch`, dan mengembalikan `202 Accepted`.
- [ ] `GET /api/v1/render/batches/{batch}` mengembalikan status & progres batch.

**Verification:**
- [ ] Feature tests pass (dengan `queue::fake()`): `cargo test report_batches`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 5  
**Files likely touched:** `database/migrations/*_create_report_batches_table.rs`, `src/models/report_batch.rs`, `src/models/mod.rs`, `src/http/handlers/report_batches.rs`, `src/routes/api.rs`, `tests/report_batches.rs`  
**Estimated scope:** Medium (5–6 files)

---

#### Task 9: Implement In-Memory ZIP Archiver & S3/MinIO Storage Uplink
**Description:** Membuat `src/services/archive.rs` untuk mengemas kumpulan PDF hasil render menjadi arsip `.zip` secara *in-memory* menggunakan `async-zip`, serta `src/actions/reports/upload_artifacts.rs` yang mengunggah file satuan atau `.zip` ke S3/MinIO menggunakan `laravel::storage` (`s3` feature).

**Required Skills:** `writing-laravel-rust-apps`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `archive::bundle_zip` menghasilkan arsip `.zip` valid yang berisi seluruh file PDF sesuai `file_name` (dengan sanitasi nama file agar tidak ada zip-slip).
- [ ] `upload_artifacts` mendukung mode `bundle_as_zip: true` (1 file ZIP) dan `bundle_as_zip: false` (upload per file ke `prefix`).
- [ ] Teruji menggunakan `storage::fake(...)` tanpa memerlukan koneksi S3/MinIO nyata.

**Verification:**
- [ ] Tests pass: `cargo test report_archive`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 1, Task 3  
**Files likely touched:** `src/services/archive.rs`, `src/actions/reports/upload_artifacts.rs`, `tests/report_archive.rs`  
**Estimated scope:** Small (3 files)

---

#### Task 10: Build Parallel Batch Compilation Job (`CompileReportBatch`) & Redis Progress Reporter
**Description:** Membuat `src/actions/reports/process_batch.rs` dan queued job `src/jobs/compile_report_batch.rs` (`#[job]`, `Queueable`) yang merender seluruh item batch secara paralel menggunakan `rayon`, memperbarui progres realtime ke Redis Hash (`HSET report:progress:{batch_id} current {n} total {total} percent {p}`) dan database `ReportBatch`, lalu mengunggah output melalui Task 9.

**Required Skills:** `writing-laravel-rust-apps`, `queues-and-workflows`, `performance-optimization`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] `CompileReportBatch` memproses seluruh `items` secara paralel di `rayon::ThreadPool` tanpa memblokir Tokio runtime.
- [ ] Progres diperbarui secara atomik ke Redis Hash (dan status akhir ke `ReportBatch` di DB).
- [ ] Jika terjadi kegagalan render pada item, status batch ditandai `failed` dengan pesan error yang jelas.
- [ ] Diuji langsung via `app.job(CompileReportBatch { ... }).await.assert_succeeded()` dengan `storage::fake()`.

**Verification:**
- [ ] Job tests pass: `cargo test compile_report_batch`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 8, Task 9  
**Files likely touched:** `src/actions/reports/process_batch.rs`, `src/jobs/mod.rs`, `src/jobs/compile_report_batch.rs`, `src/lib.rs`, `tests/compile_report_batch_job.rs`  
**Estimated scope:** Medium (5 files)

---

#### Task 11: Implement Callback Webhook Delivery & Redis Streams Consumer Command (`report:jobs`)
**Description:** Membuat `src/actions/reports/deliver_webhook.rs` (mengirim callback JSON bertanda tangan/auth token via `laravel::client` saat batch selesai/gagal) dan console command `src/console/consume_report_stream.rs` (`#[command]` untuk `ironreport:consume-stream`) yang membaca antrean Redis Streams (`XREADGROUP` pada `report:jobs`), memvalidasi payload PRD §5.2, lalu mendispatch `CompileReportBatch`.

**Required Skills:** `writing-laravel-rust-apps`, `queues-and-workflows`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] Webhook POST dikirim ke `notification.webhook_url` dengan header `Authorization: Bearer <auth_token>` dan payload status batch + daftar/lokasi file output.
- [ ] Console command `ironreport:consume-stream` menginisialisasi consumer group Redis Stream (`report:jobs`), mem-parse pesan PRD §5.2, mendispatch `CompileReportBatch`, dan melakukan `XACK`.
- [ ] Pengiriman webhook diuji dengan `client::fake()`, dan parser pesan stream diuji langsung di `tests/`.

**Verification:**
- [ ] Tests pass: `cargo test report_webhook` & `cargo test report_stream`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 10  
**Files likely touched:** `src/actions/reports/deliver_webhook.rs`, `src/console/consume_report_stream.rs`, `src/console/mod.rs`, `tests/report_webhook.rs`, `tests/report_stream.rs`  
**Estimated scope:** Medium (5 files)

---

### Checkpoint 4: Asynchronous Bulk Pipeline (After Tasks 8–11)
- [ ] Batch dapat dikirim via HTTP (`POST /api/v1/render/batches`) maupun Redis Stream (`report:jobs`)
- [ ] Parallel Rayon rendering, ZIP bundling, S3 upload, progress tracking, dan webhook delivery lulus seluruh tes
- [ ] `tasks/changelog.md` dan `tasks/todo.md` mutakhir

---

### Phase 5: Observability, Hardening & Production Packaging

#### Task 12: Add Structured JSON Tracing, Prometheus `/metrics` & Health Endpoint
**Description:** Menambahkan instrumentasi metrik Prometheus (`ironreport_render_duration_seconds`, `ironreport_pages_rendered_total`, `ironreport_active_compilations`) yang terekspos di `GET /metrics` (`src/http/handlers/metrics.rs`), memastikan log render terstruktur JSON via `tracing` (sesuai PRD §6.3), dan memverifikasi endpoint health (`/up` dan alias `/healthz` jika diperlukan).

**Required Skills:** `writing-laravel-rust-apps`, `observability-and-instrumentation`, `testing-laravel-rust-apps`

**Acceptance criteria:**
- [ ] Setiap render mencatat event `tracing::info!` terstruktur berisi `template_id`, `pages`, `duration_ms`, `bytes_out`.
- [ ] `GET /metrics` mengembalikan format text Prometheus yang memuat ketiga metrik PRD §6.3.
- [ ] `GET /healthz` (atau `/up`) mengembalikan `200 OK` dengan cepat.

**Verification:**
- [ ] Tests pass: `cargo test metrics_and_health`
- [ ] `cargo clippy --all-targets` bersih
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 5  
**Files likely touched:** `src/services/metrics.rs`, `src/http/handlers/metrics.rs`, `src/routes/api.rs`, `src/app.rs`, `tests/metrics_and_health.rs`  
**Estimated scope:** Medium (5 files)

---

#### Task 13: Concurrency Stress Tests, Memory/Latency Verification & Security Audit
**Description:** Menulis suite uji konkurensi (`tests/api_concurrency.rs`) yang menembak beberapa request paralel ke `POST /api/v1/render/pdf` dan menguji dokumen multi-halaman (100+ baris tabel), serta memverifikasi batas keamanan (rate limiting, payload limit 10 MB, directory traversal, SSRF, deterministic output).

**Required Skills:** `testing-laravel-rust-apps`, `security-and-hardening`, `performance-optimization`

**Acceptance criteria:**
- [ ] Uji konkurensi paralel lulus tanpa deadlock, panic, atau kebocoran buffer.
- [ ] Uji determinisme membuktikan 2 panggilan dengan input & frozen time identik menghasilkan output byte identik.
- [ ] Uji keamanan (traversal, payload > 10 MB, SSRF URL lokal) seluruhnya ditolak dengan status HTTP yang benar.

**Verification:**
- [ ] Tests pass: `cargo test api_concurrency`
- [ ] Full suite: `cargo test`
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 6, Task 7, Task 12  
**Files likely touched:** `tests/api_concurrency.rs`, `src/routes/api.rs`  
**Estimated scope:** Small (2 files)

---

#### Task 14: Production Release Profile & Multi-Stage Distroless/Slim Dockerfile
**Description:** Menambahkan profil `[profile.release]` optimal (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) sesuai PRD §8 dan menyusun `Dockerfile` multi-stage (builder Rust + runtime `distroless/cc-debian12` atau `debian:bookworm-slim`) yang menyalin binary, `assets/`, dan `templates/` dengan ukuran image minimal.

**Required Skills:** `shipping-and-launch`, `ci-cd-and-automation`

**Acceptance criteria:**
- [ ] `Cargo.toml` memuat `[profile.release]` sesuai spesifikasi PRD.
- [ ] `Dockerfile` multi-stage menyertakan `assets/` dan `templates/`, menjalankan proses sebagai non-root user, dan mengekspos port aplikasi.
- [ ] `cargo build --release` berhasil tanpa error.

**Verification:**
- [ ] `cargo test` && `cargo clippy --all-targets` && `cargo fmt --check`
- [ ] `cargo build --release` sukses
- [ ] Changelog updated in `tasks/changelog.md`

**Dependencies:** Task 13  
**Files likely touched:** `Cargo.toml`, `Dockerfile`, `.dockerignore`  
**Estimated scope:** Small (3 files)

---

### Checkpoint 5: Production Readiness (After Tasks 12–14)
- [ ] Seluruh Acceptance Criteria PRD (FR-01 s/d FR-05 & NFR 6.1–6.3) terpenuhi
- [ ] `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check` seluruhnya hijau
- [ ] `tasks/changelog.md` lengkap dan siap review akhir

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| **Ketidakcocokan versi `typst` / `typst-pdf` dengan Rust Edition 2024** | High | Verifikasi versi terbaru `typst` & `typst-pdf` yang kompatibel pada Task 1 (`cargo check`) sebelum menulis kode engine (fail fast). |
| **API `laravel-rust 0.1` berbeda dari asumsi Laravel PHP** | High | Wajib membaca Markdown docs bawaan crate `laravel-rust` sebelum setiap task yang menyentuh routing, validation, storage, queue, atau client. |
| **Akses jaringan/Redis/Postgres saat lokal testing di Windows** | Medium | Gunakan `refresh_database()` + framework fakes (`storage::fake`, `client::fake`, `queue::fake`) di seluruh test; pastikan environment Postgres/Redis lokal dikonfigurasi sebelum menjalankan test DB. |
| **Font TTF/OTF belum tersedia di repo** | Medium | Cek/unduh font open-source (Inter & JetBrains Mono) atau gunakan font fallback `typst-assets` saat development awal lalu bundle file TTF resmi di `assets/fonts/`. |
| **PDF/A compliance strictness pada `typst-pdf`** | Medium | Pastikan semua font ter-embed dan color space/metadata sesuai requirement `typst_pdf::PdfStandard::A_2b` / `A_3b` saat Task 6. |

---

## Open Questions (Confirmed)

1. **Prefix Route API**: Menggunakan `/api/v1/render/pdf` dan `/api/v1/render/batches` (standar `src/routes/api.rs` Laravel for Rust).
2. **Autentikasi Endpoint API**: Endpoint render & batch dilindungi **API Key / Bearer Token** (`Authorization: Bearer <token>` dengan constant-time comparison terhadap `IRONREPORT_API_TOKEN` atau token guard).
3. **Frontend Dashboard (Inertia + React)**: Fokus menyelesaikan Phase 1–5 (Headless Engine + API + Worker) terlebih dahulu, lalu dilanjutkan **Phase 6: Web Dashboard & Template Playground (Inertia + React + Tailwind)**.
4. **Database & Redis Lokal**: PostgreSQL & Redis sudah aktif di mesin lokal.

---

## Phase 6 (Planned Roadmap): Inertia + React Dashboard & Template Playground
- **Task 15**: Authenticated Dashboard Overview (ringkasan batch terbaru, metrik render, daftar template tersedia) *(Skills: `writing-laravel-rust-apps`, `auth-and-authorization`, `inertia-frontend`)*
- **Task 16**: Interactive Template Playground (pilih template, edit JSON payload, live preview/download PDF) *(Skills: `inertia-frontend`, `frontend-ui-engineering`)*
- **Task 17**: Batch Job Monitor UI (tabel status `ReportBatch`, progres realtime, unduh hasil / retry) *(Skills: `inertia-frontend`, `database-and-models`, `testing-laravel-rust-apps`)*
