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
