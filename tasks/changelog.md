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
