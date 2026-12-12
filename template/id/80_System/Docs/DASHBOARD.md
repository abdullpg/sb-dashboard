# Dashboard

Jalankan dari folder vault:
```sh
80_System/Scripts/sb-dashboard          # mencetak link web ; Ctrl+C berhenti
80_System/Scripts/sb-dashboard tray     # sama, plus ikon di system tray
```
Di Windows namanya `sb-dashboard.exe`. Jalan otomatis saat login: `sb-dashboard init <folder-vault> --lang id --autostart`.

- **Bisa:** tugas, Inbox (tangkap dan proses), note harian, cari (`/`), keuangan, tema, bahasa.
- **Aman:** tulis atomik, versi lama disimpan di `80_System/history.db` (pulihkan dari **Riwayat**), hanya localhost.
- **Bisa diubah:** tugas, transaksi, note, dan pengaturan. Note tidak bisa dihapus dari dashboard.
- **Config:** [dashboard.toml](../dashboard.toml): bahasa, port, folder, anggaran, bagian `[[source]]`.

## CLI (untuk terminal dan agen AI)
`sb-dashboard state` · `search <teks>` · `task|toggle|capture|money|inbox|daily '<json>'` — contoh di [AI_INSTRUCTIONS](../../AI_INSTRUCTIONS.md).

Browser perlu link akses satu kali: `sb-dashboard link`.

## Backup dan kunci
`backup <folder> --encrypt` · `restore-backup <file> <folder kosong>` · `lock` · `unlock` (semua lewat `80_System/Scripts/sb-dashboard …`). Sandi yang lupa tidak bisa dipulihkan. Note privat yang terkunci tidak terlihat di Obsidian sampai `unlock`.
