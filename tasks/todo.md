# Task Checklist: IronReport Engine

> **Aturan Kerja Wajib:**
> 1. Sebelum mulai setiap task, baca skill yang tercantum dan cek docs bawaan `laravel-rust`.
> 2. Setelah selesai setiap task, jalankan verifikasi (`cargo test`, `cargo clippy --all-targets`), centang item di sini, dan **catat perubahan di `tasks/changelog.md`**.

---

## Phase 1: Foundation & Core Typst Engine
- [x] **Task 1**: Configure IronReport settings (`src/config/iron_report.rs`), Cargo dependencies, `.env.example`, & base asset directories *(Skills: `writing-laravel-rust-apps`)*
- [x] **Task 2**: Implement in-memory `FontCache` (`OnceLock`/`Arc`) & hermetic `TemplateStore` with regex `^[a-z0-9_-]+$` validation *(Skills: `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`)*
- [x] **Task 3**: Implement `IronReportWorld` (`typst::World`) & Rayon-isolated `PdfRenderer` *(Skills: `writing-laravel-rust-apps`, `performance-optimization`, `testing-laravel-rust-apps`)*

### Checkpoint 1: Foundation & Core Engine
- [x] `cargo test` & `cargo clippy --all-targets` lulus
- [x] Engine dapat merender `.typ` sederhana ke PDF valid via Rayon
- [x] `tasks/changelog.md` diperbarui & direview bersama user

---

## Phase 2: Modular Templates & Synchronous HTTP API
- [x] **Task 4**: Create modular Typst templates (`components/{header,footer,tables}.typ`, `audit_lha_summary.typ`, `invoice_standard.typ`) *(Skills: `testing-laravel-rust-apps`)*
- [x] **Task 5**: Build synchronous rendering endpoint (`POST /v1/render/pdf` atau `/api/v1/render/pdf`), `Valid<RenderPdfInput>`, 10 MB limit, & feature tests *(Skills: `writing-laravel-rust-apps`, `validation-and-input`, `testing-laravel-rust-apps`)*

### Checkpoint 2: Synchronous API End-to-End
- [x] Render payload PRD §5.1 berjalan end-to-end dan mengembalikan `application/pdf`
- [x] Seluruh boundary tests (valid, 422, 404, 413) lulus
- [x] `tasks/changelog.md` diperbarui

---

## Phase 3: PDF/A Compliance, Metadata & Dynamic Assets
- [x] **Task 6**: Implement PDF/A-2b/3b compliance, metadata injection (`laravel::now()`), & UUIDv7/SHA-256 fingerprint *(Skills: `writing-laravel-rust-apps`, `testing-laravel-rust-apps`)*
- [x] **Task 7**: Implement dynamic asset resolver (Base64 & async URL fetch via `laravel::client` with SSRF guard) *(Skills: `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`)*

### Checkpoint 3: Feature-Complete Sync Engine
- [x] PDF/A, metadata, fingerprint, dan dynamic assets lulus seluruh test
- [x] `tasks/changelog.md` diperbarui

---

## Phase 4: Asynchronous Bulk Generator, Storage & Redis Streams
- [x] **Task 8**: Create `ReportBatch` model (+ policy + factory), forward-only migration, & batch submission/status API *(Skills: `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `testing-laravel-rust-apps`)*
- [x] **Task 9**: Implement in-memory ZIP archiver (`async-zip`) & S3/MinIO uploader via `laravel::storage` *(Skills: `writing-laravel-rust-apps`, `testing-laravel-rust-apps`)*
- [x] **Task 10**: Build parallel batch job `CompileReportBatch` (`#[job]`, Rayon) & realtime Redis progress hash reporter *(Skills: `writing-laravel-rust-apps`, `queues-and-workflows`, `performance-optimization`, `testing-laravel-rust-apps`)*
- [x] **Task 11**: Implement callback webhook delivery (`laravel::client`) & Redis Streams consumer command (`report:jobs`) *(Skills: `writing-laravel-rust-apps`, `queues-and-workflows`, `testing-laravel-rust-apps`)*

### Checkpoint 4: Asynchronous Bulk Pipeline
- [x] Bulk batch (ZIP & per-file S3), Redis progress, webhook, dan stream consumer lulus seluruh test
- [x] `tasks/changelog.md` diperbarui

---

## Phase 5: Observability, Hardening & Production Packaging
- [ ] **Task 12**: Add structured JSON tracing logs, Prometheus `/metrics`, & `/healthz` health check *(Skills: `writing-laravel-rust-apps`, `observability-and-instrumentation`, `testing-laravel-rust-apps`)*
- [ ] **Task 13**: Add concurrency stress tests, determinism tests, & security hardening verification *(Skills: `testing-laravel-rust-apps`, `security-and-hardening`, `performance-optimization`)*
- [ ] **Task 14**: Configure `[profile.release]` & multi-stage distroless/slim `Dockerfile` *(Skills: `shipping-and-launch`, `ci-cd-and-automation`)*

### Checkpoint 5: Production Readiness
- [ ] Full test suite, clippy, fmt, dan release build lulus
- [ ] `tasks/changelog.md` lengkap & siap review akhir

---

## Phase 6 (Roadmap): Inertia + React Dashboard & Template Playground
- [ ] **Task 15**: Authenticated Dashboard Overview (ringkasan batch, metrik render, daftar template) *(Skills: `writing-laravel-rust-apps`, `auth-and-authorization`, `inertia-frontend`)*
- [ ] **Task 16**: Interactive Template Playground (JSON editor + live PDF preview/download) *(Skills: `inertia-frontend`, `frontend-ui-engineering`)*
- [ ] **Task 17**: Batch Job Monitor UI (tabel status `ReportBatch`, progres realtime, download/retry) *(Skills: `inertia-frontend`, `database-and-models`, `testing-laravel-rust-apps`)*
