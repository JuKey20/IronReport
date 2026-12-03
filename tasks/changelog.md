# IronReport Engine — Changelog & Implementation Log

File ini mencatat **setiap perubahan, fitur baru, perbaikan, dan pembaruan** secara kronologis. Setiap entri harus mencantumkan tanggal, referensi task, skill yang digunakan, daftar file yang diubah, serta hasil verifikasi.

---

## Template Entri

```markdown
### [YYYY-MM-DD] — Task N: <Judul Singkat>
- **Status:** Done | Updated | Fixed
- **Skills Used:** `writing-laravel-rust-apps`, ...
- **Ringkasan Perubahan:**
  - ...
- **Files Touched:**
  - `path/to/file.rs`
- **Verification:**
  - `cargo test ...` (PASS)
  - `cargo clippy --all-targets` (PASS)
```

---

## Log Perubahan

### [2026-12-03] — Phase 6 (Tasks 15–17): Inertia + React Dashboard, Template Playground & Batch Monitor UI
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `inertia-frontend`, `frontend-ui-engineering`, `database-and-models`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Menambahkan `TemplateStore::list_templates()` di `src/services/engine/template_store.rs` untuk penemuan dinamis template `.typ` dalam sandbox `templates/`.
  - Membuat 3 Inertia web handlers resource-oriented: `src/http/handlers/dashboard.rs` (`GET /dashboard`), `src/http/handlers/playground.rs` (`GET /playground` & `POST /playground/render` CSRF-protected), dan `src/http/handlers/batch_monitor.rs` (`GET /batches`), serta mendaftarkannya di `src/routes/web.rs`.
  - Membangun UI React 19 + TypeScript + Tailwind CSS v4: layout bersama `resources/js/layouts/AppLayout.tsx`, tipe `resources/js/types/ironreport.ts`, halaman `Dashboard/Index.tsx` (KPI batch, runtime info, daftar template, recent batches), `Playground/Index.tsx` (JSON editor, preset PRD, pemilihan PDF/A standard, live PDF `<iframe>` preview & tombol download), serta `Batches/Index.tsx` (filter status, progress bar, refresh via `router.reload()`).
  - Menambahkan 3 Inertia & preview render feature tests di `tests/dashboard_pages.rs`.
- **Files Touched:**
  - `src/services/engine/template_store.rs`
  - `src/http/handlers/dashboard.rs`
  - `src/http/handlers/playground.rs`
  - `src/http/handlers/batch_monitor.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/web.rs`
  - `resources/js/types/ironreport.ts`
  - `resources/js/layouts/AppLayout.tsx`
  - `resources/js/pages/Dashboard/Index.tsx`
  - `resources/js/pages/Playground/Index.tsx`
  - `resources/js/pages/Batches/Index.tsx`
  - `tests/dashboard_pages.rs`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 42/42 tests across 15 test suites)
  - `cargo clippy --all-targets` (PASS — 0 warnings)
  - `npm run types:check` (PASS — 0 TypeScript errors)
  - `npm run check` (PASS — 0 warnings, 0 lint errors)
  - `npm run build` (PASS — built in 6.08s)

### [2026-12-03] — Tasks 12–14 & Checkpoint 5: Prometheus Metrics, Concurrency Tests & Production Packaging
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `observability-and-instrumentation`, `security-and-hardening`, `performance-optimization`, `shipping-and-launch`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membangun `src/services/metrics.rs` dengan `metrics-exporter-prometheus` (`ironreport_render_duration_seconds`, `ironreport_pages_rendered_total`, dan RAII gauge `ironreport_active_compilations`) yang terinstrumentasi otomatis pada `PdfRenderer::render_sync`.
  - Menambahkan handler `src/http/handlers/metrics.rs` dan mendaftarkan endpoint operasional `GET /metrics` serta `GET /healthz` di `src/routes/web.rs`.
  - Menambahkan test suite `tests/metrics_and_health.rs` (2 tests) dan `tests/api_concurrency.rs` (2 tests: 12 concurrent renders via `laravel::task::spawn` + stress test dokumen audit PDF/A-2b 120 temuan multi-halaman).
  - Mengonfigurasi `[profile.release]` (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) di `Cargo.toml` serta menambahkan `Dockerfile` multi-stage (non-root `ironreport` user) dan `.dockerignore`.
- **Files Touched:**
  - `Cargo.toml`
  - `src/services/metrics.rs`
  - `src/services/mod.rs`
  - `src/services/engine/renderer.rs`
  - `src/http/handlers/metrics.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/web.rs`
  - `tests/metrics_and_health.rs`
  - `tests/api_concurrency.rs`
  - `Dockerfile`
  - `.dockerignore`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 39/39 tests across 14 test suites)
  - `cargo clippy --all-targets` (PASS — 0 warnings)

### [2026-12-03] — Tasks 10–11 & Checkpoint 4: Parallel Batch Job, Redis Progress, Webhook & Redis Streams Consumer
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `queues-and-workflows`, `performance-optimization`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membangun `actions::reports::process_batch` (`src/actions/reports/process_batch.rs`) yang mengompilasi seluruh item batch secara paralel di `rayon::ThreadPool` (`par_iter`), memperbarui progres realtime ke Redis Hash (`report:progress:{batch_id}`), mengunggah hasil ke S3/MinIO, memperbarui status `ReportBatch` di PostgreSQL (`processing` -> `completed` / `failed`), dan memicu webhook callback.
  - Menyambungkan queued job `CompileReportBatch` (`src/jobs/compile_report_batch.rs`) ke `process_batch` dan menambahkan accessor `PdfRenderer::pool()`.
  - Membangun `actions::reports::deliver_webhook` (`src/actions/reports/deliver_webhook.rs`) via `laravel::http::client` dengan Bearer `auth_token` opsional dan timeout 10 detik.
  - Membangun console command `ironreport:consume-stream` (`src/console/consume_report_stream.rs`) dengan `XGROUP CREATE ... MKSTREAM`, `XREADGROUP`, `enqueue_stream_message`, dan `XACK` pada Redis Stream `report:jobs`.
  - Menambahkan test suite `tests/compile_report_batch_job.rs` (2 tests: happy path ZIP + S3 + webhook via `storage::fake` & `client::fake`, serta failure path) dan `tests/report_stream.rs` (1 test: parsing PRD §5.2 stream payload + persist DB + `queue::fake()`).
- **Files Touched:**
  - `src/services/engine/renderer.rs`
  - `src/actions/reports/deliver_webhook.rs`
  - `src/actions/reports/process_batch.rs`
  - `src/actions/reports/mod.rs`
  - `src/jobs/compile_report_batch.rs`
  - `src/console/consume_report_stream.rs`
  - `src/console/mod.rs`
  - `src/lib.rs`
  - `tests/compile_report_batch_job.rs`
  - `tests/report_stream.rs`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 35/35 tests)
  - `cargo clippy --all-targets` (PASS — 0 warnings)

### [2026-12-03] — Task 9: In-Memory ZIP Archiver & S3/MinIO Storage Uplink
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membuat `src/services/archive.rs` dengan `bundle_zip` berbasis `async_zip` (Deflate, in-memory) dan `sanitize_entry_name` untuk mencegah zip-slip.
  - Membuat `src/actions/reports/upload_artifacts.rs` yang mendukung mode `bundle_as_zip: true` maupun upload per file ke disk storage (`laravel::storage::disk`).
  - Menambahkan test suite `tests/report_archive.rs` menggunakan `storage::fake("s3")` untuk memverifikasi validitas ZIP, blokir zip-slip, dan kedua mode upload.
- **Files Touched:**
  - `src/services/archive.rs`
  - `src/services/mod.rs`
  - `src/actions/reports/upload_artifacts.rs`
  - `src/actions/reports/mod.rs`
  - `tests/report_archive.rs`
- **Verification:**
  - `cargo test --test report_archive` (PASS — 2/2 tests, 0.26s)

### [2026-12-03] — Task 8: `ReportBatch` Model, Migration & Batch Submission/Status API
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `auth-and-authorization`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membuat migration forward-only `database/migrations/2026_12_03_000001_create_report_batches_table.rs` untuk melacak batch report (`batch_id`, `organization_id`, `template_id`, `status`, `total_items`, `completed_items`, `bundle_as_zip`, `storage_prefix`, `output_path`, `error_message`).
  - Membuat model `ReportBatch` + `ReportBatchFactory` (states `completed`, `failed`) dalam satu file `src/models/report_batch.rs`.
  - Mendefinisikan nested validated DTO batch PRD §5.2 (`BatchStorageDestination`, `BatchItem`, `BatchNotification`, `BatchPayload`) di `src/actions/reports/batch_types.rs` dan job `CompileReportBatch` di `src/jobs/compile_report_batch.rs`.
  - Membangun handler `src/http/handlers/report_batches.rs` (`POST /api/v1/render/batches` -> `202 Accepted` + dispatch job, `GET /api/v1/render/batches/{batch_id}` -> status & persentase progres).
  - Menambahkan 4 feature tests di `tests/report_batches.rs` (401 unauthenticated, 422 empty items, 202 persist DB + `queue::fake()` assertion, 200/404 status lookup).
- **Files Touched:**
  - `Cargo.toml`
  - `database/migrations/2026_12_03_000001_create_report_batches_table.rs`
  - `src/models/report_batch.rs`
  - `src/models/mod.rs`
  - `src/actions/reports/batch_types.rs`
  - `src/actions/reports/mod.rs`
  - `src/jobs/compile_report_batch.rs`
  - `src/jobs/mod.rs`
  - `src/http/handlers/report_batches.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/api.rs`
  - `src/lib.rs`
  - `tests/report_batches.rs`
- **Verification:**
  - `cargo test --test report_batches` (PASS — 4/4 tests, 0.29s)

### [2026-12-03] — Task 7 & Checkpoint 3: Dynamic Asset Resolver (Base64 & Async URL Fetch + SSRF Guard)
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membuat `src/services/assets.rs` untuk memproses aset dinamis (logo, tanda tangan) dari string Base64/data URI maupun URL eksternal via `laravel::http::client` dengan timeout 5 detik, batas ukuran 2 MB per aset, validasi nama file ketat (`^[a-z0-9_-]+\.(png|jpg|jpeg|svg)$`), serta proteksi anti-SSRF (memblokir `localhost`, `*.local`, `*.internal`, loopback/private/link-local/CGNAT IPv4 & IPv6 termasuk metadata cloud `169.254.169.254`).
  - Mengintegrasikan `assets: Option<HashMap<String, String>>` ke `StorePdfRender`, `RenderPdfParams`, `actions::reports::render_pdf`, dan `RenderReportError`, lalu menyuntikkannya ke virtual path `/dynamic/<name>` pada `IronReportWorld`.
  - Memperbarui template `audit_lha_summary.typ` dan `invoice_standard.typ` agar mendukung `data.logo_path` dinamis (fallback ke `/branding/logo_placeholder.svg`).
  - Menambahkan 4 feature tests di `tests/dynamic_assets.rs` (Base64 SVG logo, remote HTTPS URL dengan `client::fake()`, blokir SSRF 6 vektor tanpa request keluar, dan penolakan nama file traversal).
- **Files Touched:**
  - `src/services/assets.rs`
  - `src/services/mod.rs`
  - `src/actions/reports/render_pdf.rs`
  - `src/actions/reports/mod.rs`
  - `src/http/handlers/pdf_renders.rs`
  - `templates/audit_lha_summary.typ`
  - `templates/invoice_standard.typ`
  - `tests/dynamic_assets.rs`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 26/26 tests)
  - `cargo clippy --all-targets` (PASS — 0 warnings)

### [2026-12-03] — Task 6: PDF/A-2b/3b Compliance, Metadata & SHA-256/UUIDv7 Fingerprint
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Menambahkan `PdfCompliance` (`standard`, `pdf-a-2b`, `pdf-a-3b`) dan `current_pdf_timestamp()` (berbasis `laravel::now()`) di `src/services/engine/renderer.rs`.
  - Menyematkan metadata `creator` ("IronReport Engine"), `ident` deterministik, `timestamp`, dan `standards` pada `typst_pdf::PdfOptions`, serta menghasilkan SHA-256 `fingerprint` dan UUIDv7 `document_id` pada `RenderOutput`.
  - Menambahkan custom validation rule `PdfStandardRule` di `src/rules.rs` dan field opsional `pdf_standard` pada `StorePdfRender`, dengan header respons `X-IronReport-Fingerprint`, `X-IronReport-Document-Id`, dan `X-IronReport-Pdf-Standard`.
  - Menambahkan 4 feature tests di `tests/pdf_metadata.rs` (PDF/A-2b, PDF/A-3b, determinisme fingerprint dengan `app.freeze_time()`, dan 422 untuk standar tidak valid).
- **Files Touched:**
  - `Cargo.toml`
  - `src/services/engine/renderer.rs`
  - `src/services/engine/mod.rs`
  - `src/rules.rs`
  - `src/actions/reports/render_pdf.rs`
  - `src/http/handlers/pdf_renders.rs`
  - `tests/pdf_metadata.rs`
- **Verification:**
  - `cargo test --test pdf_metadata` (PASS — 4/4 tests, 0.44s)

### [2026-12-03] — Task 5 & Checkpoint 2: Synchronous Endpoint `POST /api/v1/render/pdf`, API Auth & Payload Limit
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `validation-and-input`, `auth-and-authorization`, `security-and-hardening`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Menambahkan `IRONREPORT_API_TOKEN` pada `src/config/iron_report.rs` dan `.env.example`.
  - Membuat reusable validation rule `TemplateId` di `src/rules.rs` untuk memvalidasi `template_id` (`^[a-z0-9_-]+$`).
  - Membuat middleware `authenticate_api_token` (mendukung `Authorization: Bearer` & `X-API-Key` dengan constant-time comparison, fail-closed `401`) dan `enforce_payload_limit` (`413 Payload Too Large`, default 10 MB) di `src/http/middleware/api.rs`.
  - Membuat domain action `actions::reports::render_pdf` (`src/actions/reports/render_pdf.rs`) dengan structured `tracing::info!` (`template_id`, `pages`, `duration_ms`, `bytes_out`).
  - Membuat lean resource-oriented handler `src/http/handlers/pdf_renders.rs` (`store`) dengan `Valid<StorePdfRender>` (`#[laravel::input]`) dan mendaftarkan route `POST /api/v1/render/pdf` di `src/routes/api.rs`.
  - Menambahkan 7 HTTP feature tests di `tests/pdf_renders.rs` (401 unauthenticated, 401 invalid token, 422 invalid `template_id`, 404 missing template, 413 oversized payload, 200 Bearer token LHA PDF, 200 `X-API-Key` Invoice PDF).
- **Files Touched:**
  - `src/config/iron_report.rs`
  - `.env.example`
  - `src/rules.rs`
  - `src/http/middleware/api.rs`
  - `src/http/middleware/mod.rs`
  - `src/actions/mod.rs`
  - `src/actions/reports/mod.rs`
  - `src/actions/reports/render_pdf.rs`
  - `src/http/handlers/pdf_renders.rs`
  - `src/http/handlers/mod.rs`
  - `src/routes/api.rs`
  - `src/lib.rs`
  - `tests/pdf_renders.rs`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 18/18 tests: `api`, `welcome`, `engine_sandbox`, `pdf_renderer`, `template_compile`, `pdf_renders`)
  - `cargo clippy --all-targets` (PASS — 0 warnings)

### [2026-12-03] — Task 4: Modular Typst Templates (`components`, `audit_lha_summary`, `invoice_standard`)
- **Status:** Done
- **Skills Used:** `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Mencatat keputusan arsitektur user pada `tasks/plan.md` & `tasks/todo.md` (prefix `/api/v1/...`, autentikasi API Key/Bearer Token, dan roadmap Phase 6 Inertia Dashboard).
  - Membuat komponen Typst modular di `templates/components/`: `header.typ` (SVG branding + badge), `footer.typ` (dynamic page counter "Halaman X dari Y"), dan `tables.typ` (format Rupiah IDR, severity badge, confidential watermark, repeating multi-page table header).
  - Membuat template produksi `templates/audit_lha_summary.typ` (sesuai PRD §5.1) dan `templates/invoice_standard.typ` (sesuai PRD §5.2).
  - Menambahkan test suite `tests/template_compile.rs` untuk verifikasi kompilasi kedua template termasuk multi-page table flow (45 temuan).
- **Files Touched:**
  - `tasks/plan.md`
  - `tasks/todo.md`
  - `templates/components/header.typ`
  - `templates/components/footer.typ`
  - `templates/components/tables.typ`
  - `templates/audit_lha_summary.typ`
  - `templates/invoice_standard.typ`
  - `tests/template_compile.rs`
- **Verification:**
  - `cargo test --test template_compile` (PASS — 3/3 tests, 0.65s)

### [2026-12-03] — Task 3 & Checkpoint 1: Typst World Trait & Rayon-Isolated PdfRenderer
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `performance-optimization`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Mengimplementasikan `IronReportWorld` (`src/services/engine/world.rs`) dengan trait `typst::World` (injeksi virtual `/data.json` & extra virtual files, akses hermetic khusus `VirtualRoot::Project`, `OnceLock<LazyHash<Library>>`, serta tanggal deterministik).
  - Mengimplementasikan `PdfRenderer` (`src/services/engine/renderer.rs`) yang mengisolasi kompilasi Typst & ekspor `typst_pdf::pdf` ke `rayon::ThreadPool` terpisah (`oneshot::channel`) agar runtime Tokio tidak terblokir, dengan resolusi tanggal default lewat `laravel::now().date()`.
  - Menambahkan `typst-layout = "0.15"` di `Cargo.toml` untuk tipe `PagedDocument`.
  - Menambahkan test suite `tests/pdf_renderer.rs` (`#[laravel::test]`) untuk verifikasi render PDF valid (`%PDF-`), determinisme bit-for-bit, dan pemetaan syntax error tanpa panic.
- **Files Touched:**
  - `Cargo.toml`
  - `src/services/engine/world.rs`
  - `src/services/engine/renderer.rs`
  - `src/services/engine/mod.rs`
  - `tests/pdf_renderer.rs`
- **Verification:**
  - `cargo fmt` (PASS)
  - `cargo test` (PASS — 8/8 tests: `api`, `welcome`, `engine_sandbox`, `pdf_renderer`)
  - `cargo clippy --all-targets` (PASS — 0 warnings)

### [2026-12-03] — Task 2: In-Memory FontCache & Hermetic TemplateStore Sandbox
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`, `security-and-hardening`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Membangun `FontCache` (`src/services/engine/font_cache.rs`) dengan in-memory caching berbasis `OnceLock<Arc<FontCache>>` yang memuat font kustom dari `assets/fonts/` serta fallback `typst-assets` (zero disk I/O per render).
  - Membangun `TemplateStore` (`src/services/engine/template_store.rs`) dengan validasi regex ketat `^[a-z0-9_-]+$` untuk `template_id` dan proteksi path traversal / canonical root check khusus folder `templates/` dan `assets/branding/`.
  - Mendefinisikan `EngineError` terstruktur di `src/services/engine/error.rs` dan mendaftarkan `pub mod services;` di `src/lib.rs`.
  - Menambahkan test suite `tests/engine_sandbox.rs` untuk memverifikasi font cache, validasi `template_id`, blokir traversal, dan pembacaan aset branding.
- **Files Touched:**
  - `src/services/mod.rs`
  - `src/services/engine/mod.rs`
  - `src/services/engine/error.rs`
  - `src/services/engine/font_cache.rs`
  - `src/services/engine/template_store.rs`
  - `src/lib.rs`
  - `tests/engine_sandbox.rs`
- **Verification:**
  - `cargo test --test engine_sandbox` (PASS — 3/3 tests, 0.02s)
  - `cargo clippy --all-targets` (PASS)

### [2026-12-03] — Task 1: Configure IronReport Settings, Dependencies & Base Asset Layout
- **Status:** Done
- **Skills Used:** `writing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Menambahkan dependensi inti Phase 1 (`typst 0.15`, `typst-pdf 0.15`, `typst-assets 0.15`, `rayon`, `regex`) serta mengaktifkan fitur `s3` pada `laravel-rust` di `Cargo.toml`.
  - Membuat konfigurasi terstruktur `IronReport` (`#[derive(Section)]`) di `src/config/iron_report.rs` dan mendaftarkannya di `src/config/mod.rs`.
  - Menambahkan variabel lingkungan `IRONREPORT_*` ke `.env.example`.
  - Menyiapkan direktori dasar `assets/fonts/`, `assets/branding/logo_placeholder.svg`, dan `templates/components/`.
- **Files Touched:**
  - `Cargo.toml`
  - `src/config/iron_report.rs`
  - `src/config/mod.rs`
  - `.env.example`
  - `assets/branding/logo_placeholder.svg`
  - `assets/fonts/README.md`
  - `templates/components/.gitkeep`
- **Verification:**
  - `cargo test` (PASS — 2/2 baseline tests)
  - `cargo clippy --all-targets` (PASS)

### [2026-12-03] — Initial Planning & Task Breakdown
- **Status:** Done
- **Skills Used:** `planning-and-task-breakdown`, `writing-laravel-rust-apps`, `database-and-models`, `validation-and-input`, `queues-and-workflows`, `testing-laravel-rust-apps`
- **Ringkasan Perubahan:**
  - Menganalisis PRD `PROJECT_PRD_IRONREPORT.md` dan menyelaraskannya dengan arsitektur workspace **Laravel for Rust** (`laravel-rust 0.1`, Edition 2024).
  - Menyusun rencana implementasi bertahap dalam 5 fase (14 task S/M terverifikasi + 5 checkpoint) dengan pemetaan skill wajib di setiap task.
  - Menyiapkan sistem pelacakan progres (`tasks/todo.md`) dan pencatatan perubahan (`tasks/changelog.md`).
- **Files Touched:**
  - `tasks/plan.md`
  - `tasks/todo.md`
  - `tasks/changelog.md`
- **Verification:**
  - Mode perencanaan read-only terhadap kode aplikasi; seluruh task memiliki acceptance criteria, verification step, dependency order, dan skill gate.
