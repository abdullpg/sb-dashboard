# RULES — Aturan & Konvensi

## Penamaan
- Folder utama: `NN_Title_Case`. Subfolder: `Title_Case`.
- File: `Judul Bebas.md` untuk note permanen; tanggal ISO `YYYY-MM-DD` untuk berbasis waktu.
- Harian `2026-12-12.md` · Mingguan `2026-W50.md` · Bulanan `2026-12.md` · Transaksi bulanan `2026-12.md` per folder.
- Proyek: folder `Nama Proyek/` dengan note utama `Nama Proyek.md`.
- Tanpa spasi ganda, tanpa karakter `/ \ : * ? " < > |`.

## Frontmatter minimal
```yaml
---
type: knowledge
status: draft        # draft | active | done | archived
created: 2026-12-12
source: human        # human | ai-draft | ai-verified | external | unverified
---
```
Tambah field lain hanya bila dipakai.

## Provenance (`source`)
| Nilai | Arti |
|---|---|
| `human` | Ditulis/ditegaskan pemilik |
| `ai-draft` | Ditulis AI, belum dicek manusia |
| `ai-verified` | AI + sumber dicek, URL dicatat |
| `external` | Kutipan/ringkasan sumber luar (wajib URL/referensi) |
| `unverified` | Klaim tanpa bukti, jangan dijadikan dasar keputusan |

Wawasan sendiri ditulis dengan kata sendiri; kutipan diberi tanda `>` dan sumber.

## Tautan & tag
- Gunakan `[[wikilink]]` antar note; setiap note permanen punya ≥1 tautan keluar (ke Map atau note lain).
- Tag hanya untuk domain/status lintas folder (`#ai`, `#iot`). Jangan buat tag per note.

## Tugas
Format Obsidian Tasks, satu baris: `- [ ] Aksi #proyek 📅 2026-12-20 [[Proyek]]`. Hanya di `Tasks.md`.

## Keuangan
IDR, angka bulat tanpa titik (`150000`). Pengeluaran negatif tidak dipakai; kolom `type` = `income|expense`. Jangan mengarang transaksi/saldo.

## Rahasia
Dilarang menyimpan password, API key, token di note. Simpan di password manager; catat hanya *lokasi*-nya.

## Arsip
Jangan hapus. Pindah ke `90_Archive/<Area>/` dan pertahankan nama file.
