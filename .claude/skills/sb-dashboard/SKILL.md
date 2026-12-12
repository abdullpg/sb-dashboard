---
name: sb-dashboard
description: "Use when changing, debugging, or rebuilding the Second Brain web dashboard or CLI (sb-dashboard Rust binary, ui.html, dashboard.toml)."
---

# sb-dashboard

Peta file di `README.md`: `src/*.rs` per bagian, UI di `ui/`, isi vault baru di `template/{en,id}` (ubah keduanya).

## Invarian (jangan dilanggar)
- Semua penulisan lewat `Config::act` (kunci antar-proses). `save` mencatat versi lama ke `history.db` dulu, lalu tulis atomik.
- Uang: `ledger.rs`. `sync` (impor Markdown) sebelum baca/ubah; baris tak terbaca = file tidak disentuh.
- File gagal dibaca = error, bukan dianggap kosong.
- Edit bebas hanya `.md` di dalam vault dan `dashboard.toml` (`edit.rs`); note tidak bisa dihapus.
- Bind `127.0.0.1`; cek `Host`; POST wajib `application/json`.
- Semua `/api/*` wajib cookie kunci akses; CSP `default-src 'self'` (tanpa script/style inline atau sumber luar; font ditanam di `ui/fonts`).
- UI: `textContent`, bukan `innerHTML`; tanpa CDN, tanpa Node.js. Semua file JS berbagi satu scope: nama global jangan bentrok.

## Siklus
1. Tambah assert di `writes_are_safe` untuk perilaku baru.
2. `cargo test && cargo build --release`; cek OS lain: `cargo check --target x86_64-pc-windows-gnu` dan `aarch64-apple-darwin`.
3. Pasang: `target/release/sb-dashboard init <vault>` (file yang ada tidak ditimpa).
4. Coba di **salinan** vault (ubah `port`), jangan isi data uji ke vault asli. UI: cek screenshot di lebar desktop dan sempit.
5. Teks UI baru: isi `en` dan `id` di `ui/js/i18n.js`; error Rust berbahasa Inggris + entri `ERR_ID`.
