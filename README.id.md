# sb-dashboard — Second Brain lokal

[English](README.md) · **Bahasa Indonesia**

**Catatan, tugas, dan uang dalam file biasa di komputer sendiri, dijalankan satu program kecil.** Tanpa akun, tanpa cloud, tanpa Node.js, tanpa Docker.

![Dashboard dengan data contoh: prioritas, inbox, tugas, dan uang bulan ini](docs/dashboard-id.png)

## Yang didapat
- **Vault siap pakai** yang bisa dibuka di Obsidian: folder, template, dan panduan.
- **Dashboard** di browser, ikon tray, dan perintah terminal: prioritas, Inbox, tugas, proyek, pencarian, editor.
- **Pencatatan uang** pribadi dan usaha: rekening, anggaran, target tabungan, tagihan, laporan bulanan.
- **Pengaman:** riwayat versi, backup terenkripsi, dan folder privat yang bisa dikunci.
- **Agen AI, opsional:** instruksi dan skill untuk Claude Code, OpenCode, Codex, dan Gemini CLI.
- Bahasa Inggris dan Indonesia, tema terang dan gelap.

## Mulai cepat
Unduh sesuai sistem dari [Releases](https://github.com/abdullpg/sb-dashboard/releases), ekstrak, lalu:

**Linux dan macOS**
```sh
./sb-dashboard init ~/SecondBrain --lang id
~/SecondBrain/80_System/Scripts/sb-dashboard tray
```
**Windows** (PowerShell)
```powershell
.\sb-dashboard.exe init $HOME\SecondBrain --lang id
& "$HOME\SecondBrain\80_System\Scripts\sb-dashboard.exe" tray
```
Buka link yang dicetak (`sb-dashboard link` menampilkannya lagi).

Program belum ditandatangani. Windows: *More info* → *Run anyway*. macOS: `xattr -d com.apple.quarantine sb-dashboard`. Tray di Linux butuh StatusNotifierItem (KDE, atau GNOME dengan AppIndicator).

**Dari sumber** (butuh [Rust](https://rustup.rs) 1.89+): `./setup.sh ~/SecondBrain --lang id`, atau `.\setup.ps1 $HOME\SecondBrain --lang id` di Windows.

`init` menanyakan bahasa (`--lang en|id`), agen AI (`--tools`), riwayat git lokal (`--git`), dan jalan saat login (`--autostart`). File yang sudah ada tidak ditimpa.

**Selengkapnya ada di [panduan lengkap](template/id/80_System/Docs/GUIDE.md):** pemakaian harian, pengaturan uang, config, perintah, update, masalah umum.

## Data Anda
| Data | Disimpan sebagai |
|---|---|
| Catatan, tugas | Markdown |
| Uang | SQLite, selaras dengan tabel Markdown bulanan yang bisa diedit |
| Versi lama | Riwayat SQLite |

```sh
sb-dashboard backup /folder/di/luar/vault --encrypt   # salinan utuh, termasuk database
sb-dashboard restore-backup <file> <folder kosong>    # juga untuk pindah komputer
sb-dashboard lock                                     # enkripsi folder privat
sb-dashboard unlock
```
Enkripsi memakai format [age](https://age-encryption.org). **Sandi yang lupa tidak bisa dipulihkan.**

## Privasi dan keamanan
- Program tidak menyambung ke internet. Dashboard hanya di `127.0.0.1` dan butuh kunci akses.
- `99_Private/` tidak dibaca program dan diabaikan git. Itu bukan enkripsi: program lain yang jalan sebagai Anda masih bisa membukanya sampai di-`lock`.
- Agen AI yang Anda pakai mengirim apa yang dibacanya ke penyedianya.
- Belum ada audit keamanan dari luar. Lihat [SECURITY.md](SECURITY.md).

## Status
Proyek muda, belum banyak diuji orang. Versi Windows dan macOS lulus uji otomatis tetapi jarang dipakai langsung. Belum ada aplikasi ponsel dan sinkron. Laporan bug dipersilakan di [Issues](https://github.com/abdullpg/sb-dashboard/issues).

Pencarian diukur di Linux 12 thread, sekitar 30 sampai 60 ms pada 20.000 note.

## Kontribusi
Lihat [CONTRIBUTING.md](CONTRIBUTING.md) dan [CHANGELOG.md](CHANGELOG.md). Dibuat dengan bantuan AI (Claude).

## Lisensi
[GNU AGPL-3.0-only](LICENSE). Boleh dipakai, dipelajari, dibagikan, dan diubah. Bila didistribusikan, atau versi ubahan dipakai orang lain lewat jaringan, sumbernya wajib dibuka dengan lisensi yang sama. Tanpa jaminan. Isi vault tetap milik Anda.

Font: [Literata](ui/fonts/OFL-Literata.txt) dan [IBM Plex Sans](ui/fonts/OFL-IBMPlexSans.txt), SIL Open Font License 1.1.
