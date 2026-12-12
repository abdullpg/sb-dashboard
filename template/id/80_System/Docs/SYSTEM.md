# SYSTEM — Arsitektur

Gabungan praktis: **PARA** (Projects/Areas/Resources/Archive) + **Zettelkasten** (note atomik saling terhubung) + **GTD** (capture → proses → eksekusi). Dipakai seperlunya, bukan dogma.

## Pemetaan metodologi
| Konsep | Lokasi |
|---|---|
| Projects | `20_Work/Projects/<Nama>/` |
| Areas | `10_Self`, `60_Money`, `20_Work/Business` |
| Resources | `30_Knowledge`, `40_Research`, `50_Writing/Reference` |
| Archive | `90_Archive` |
| Capture (GTD) | `00_Inbox` |
| Next actions | [Tasks](../../20_Work/Tasks/Tasks.md) (satu-satunya daftar tugas) |

## Keputusan desain
- **Domain ilmu = tag + peta (`30_Knowledge/Maps`), bukan folder.** Tambah topik baru tanpa menambah folder.
- **Status = frontmatter, bukan folder.** Pindah ke `90_Archive` hanya saat selesai.
- **Satu daftar tugas.** Tugas proyek ditulis di `Tasks.md` dengan tautan `[[Proyek]]`, bukan daftar per proyek.
- **Keuangan pribadi vs bisnis dipisah** di level folder.
- **Provenance** (siapa penulis/asal isi) dicatat di frontmatter `source`, lihat [RULES](RULES.md).

## Alur data
`Inbox → (proses) → Self | Work | Knowledge | Research | Writing | Money → (selesai) → Archive`
AI membaca `70_AI/Context` lebih dulu, bekerja, lalu menulis log/handoff di `70_AI`.

## Tipe note (`type` di frontmatter)
`daily weekly monthly project task knowledge research book meeting draft transaction decision handoff`

## Pemeliharaan
Review mingguan menyapu Inbox & Tasks. Backup: salin vault ke `80_System/Backups/` (diabaikan git) atau pakai git. Perubahan struktur dicatat di [CHANGELOG](CHANGELOG.md).
