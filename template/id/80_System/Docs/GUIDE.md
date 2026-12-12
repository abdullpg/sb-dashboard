# Second Brain — panduan lengkap

## Daftar isi
1. Gagasan · 2. Pasang · 3. Folder · 4. Pemakaian harian · 5. Dashboard · 6. Uang · 7. Note dan Obsidian · 8. Keamanan · 9. Agen AI · 10. Pengaturan · 11. Perintah · 12. Update dan banyak komputer · 13. Masalah umum · 14. Batasan

## 1. Gagasan
Semua berupa file di komputer Anda. Note dan tugas berupa Markdown. Uang disimpan di database kecil yang selaras dengan tabel Markdown. Satu program, `sb-dashboard`, menyediakan dashboard web, ikon tray, dan perintah terminal. Tidak ada yang dikirim ke internet.

Di bawah ini, `sb` berarti `80_System/Scripts/sb-dashboard` di dalam vault (`sb-dashboard.exe` di Windows).

## 2. Pasang
| Cara | Perintah |
|---|---|
| Dari rilis | `./sb-dashboard init ~/SecondBrain --lang id` |
| Dari sumber, Linux/macOS | `./setup.sh ~/SecondBrain --lang id` |
| Dari sumber, Windows PowerShell | `.\setup.ps1 $HOME\SecondBrain --lang id` |

Di terminal, `init` tanpa opsi akan bertanya: folder, bahasa (`--lang en|id`), agen AI (`--tools claude,opencode,codex,gemini|all|none`), riwayat git lokal (`--git`), jalan saat login (`--autostart`). File yang sudah ada tidak ditimpa.

Jalankan `sb`, lalu buka link yang dicetak. Link berisi kunci akses; browser mengingatnya, jadi cukup sekali. `sb link` mencetaknya lagi.

- **Tray:** `sb tray`. Linux butuh dukungan StatusNotifierItem (KDE, atau GNOME + AppIndicator).
- **Sebagai jendela aplikasi:** buka dashboard di Chrome atau Edge, lalu *Install page as app*.

## 3. Folder
| Folder | Isi |
|---|---|
| `00_Inbox` | apa pun yang baru, belum dipilah |
| `10_Self` | identitas, tujuan, kebiasaan, jurnal, keputusan, belajar |
| `20_Work` | proyek, daftar tugas, bisnis |
| `30_Knowledge` | note permanen, sumber, peta topik |
| `40_Research` | riset aktif dan selesai |
| `50_Writing` | ide, draf, terbit |
| `60_Money` | transaksi, laporan, rencana |
| `70_AI` | konteks, handoff, log untuk agen AI |
| `80_System` | pengaturan, template, panduan, program |
| `90_Archive` | yang selesai atau tidak aktif |
| `99_Private` | milik Anda; program tidak membacanya |

## 4. Pemakaian harian
- **Pagi:** tab *Hari ini*, tulis satu sampai tiga prioritas.
- **Siang:** tangkap pikiran (tekan `n`). Jangan dipilah dulu.
- **Malam:** proses Inbox.
- **Mingguan:** salin template *Weekly Review*; tiap proyek aktif harus punya aksi berikutnya.
- **Bulanan:** *Monthly Review*, lalu *Simpan laporan bulanan* di bagian uang.

## 5. Dashboard
| Bagian | Fungsi |
|---|---|
| Bilah atas | bahasa, pengaturan, tema (otomatis, terang, gelap) |
| Hari ini / Semua | hanya yang penting hari ini, atau semuanya |
| Cari (`/`) | semua kata yang diketik harus ada di note; `Esc` mengosongkan |
| Tangkap (`n`) | menyimpan note baru ke Inbox |
| Prioritas | membuat note hari ini sekali; sesudahnya ubah dengan mengeklik note-nya |
| Inbox | per item: jadikan tugas, pengetahuan, riset, ide tulisan, atau arsip. File dipindah, tidak dihapus atau ditimpa |
| Tugas | tambah dengan proyek dan tenggat; centang, ubah, hapus. Yang jatuh tempo ditandai |
| Bagian lain | proyek aktif, riset, tulisan, tujuan, aktivitas AI |
| Klik nama note | membuka editor; simpan ditolak bila file berubah di luar |
| Update template | versi baru file sistem, konfirmasi satu per satu |
| Riwayat | pulihkan versi lama file yang pernah diubah program |

**Tugas** ada di `20_Work/Tasks/Tasks.md`, satu baris satu tugas: `- [ ] Telepon pemasok [[Proyek]] 📅 2026-02-01`.

**Proyek:** `20_Work/Projects/Nama/Nama.md` dari template *Project*. Dashboard membaca `status`, `deadline`, dan baris `**Next action:**`.

## 6. Uang
Dua buku terpisah: `Personal` dan `Business`. Jumlah berupa bilangan bulat.

| Tipe | Arti kategori | Arti akun |
|---|---|---|
| income | sumber uang | tempat uang masuk |
| expense | untuk apa | tempat membayar |
| transfer | rekening tujuan | rekening asal |

Rekening, target, tagihan, dan anggaran diatur di Pengaturan (`dashboard.toml`):
```toml
[budget]
Personal = 3000000

[category_budget.Personal]
makan = 1500000

[[account]]
name = "bank"
book = "Personal"
opening = 2000000

[[account]]
name = "tunai"

[[goal]]
name = "Dana darurat"
target = 10000000
account = "bank"

[[recurring]]
name = "Internet"
amount = 300000
day = 5
category = "tagihan"
account = "bank"
```
- **Saldo** = saldo awal ditambah semua transaksi sampai bulan ini.
- Setelah sebuah buku punya rekening, nama rekening yang salah ketik ditolak.
- Kemajuan **target** adalah saldo rekeningnya.
- **Tagihan** dianggap lunas bila bulan ini ada pengeluaran dengan deskripsi sama dengan nama tagihan; tombol *Catat pembayaran* melakukannya.
- Tabel ada di `60_Money/<buku>/Transactions/YYYY-MM.md` dan boleh diedit di Obsidian. Baris yang tidak terbaca dilaporkan, dan file tidak disentuh sampai diperbaiki.

## 7. Note dan Obsidian
Buka folder vault di Obsidian seperti biasa. Template ada di `80_System/Templates` (plugin bawaan *Templates*). `Dashboard.md` memakai plugin komunitas *Tasks* dan *Bases*.

Frontmatter: `type`, `status`, `created`, `source` (`human`, `ai-draft`, `ai-verified`, `external`, `unverified`). Hubungkan note dengan `[[...]]`.

## 8. Keamanan
| Perlindungan | Melindungi dari | Tidak melindungi dari |
|---|---|---|
| Hanya `127.0.0.1` dengan kunci akses | komputer lain dan user lain | program yang jalan sebagai Anda |
| Tulis atomik dan riwayat | edit keliru lewat program | edit langsung di editor lain baru tercatat saat program menimpa file itu |
| `99_Private` | diabaikan program dan git | program yang jalan sebagai Anda tetap bisa membuka |
| `lock` | enkripsi sungguhan selama terkunci | setelah `unlock` terbaca lagi |

**Backup**
```sh
sb backup /drive/lain --encrypt
sb restore-backup <file> <folder kosong>
```
Berisi note dan database, tanpa program, kunci, atau `.git`. Tanpa `--encrypt`, file privat yang terbuka tidak ikut. Coba pulihkan sekali.

**Brankas**
```sh
sb lock       # 99_Private menjadi 99_Private.age
sb unlock     # file kembali; arsip disimpan sebagai 99_Private.age.previous
```
**Sandi yang lupa tidak bisa dipulihkan.** File asli yang dihapus mungkin masih tersisa di disk, jadi pakai juga enkripsi disk. Formatnya [age](https://age-encryption.org).

Password dan API key disimpan di password manager, bukan di note.

## 9. Agen AI
`AI_INSTRUCTIONS.md` adalah buku aturannya. Skill: `second-brain` serta `-planning`, `-research`, `-review`, `-writing`, `-finance`, `-learning`, `-business`, dan `anti-slop`. Agen: librarian, researcher, editor, planner, finance, strategist, tutor, critic.

Claude Code dan OpenCode diatur untuk bertanya sebelum menyentuh `99_Private`; Gemini CLI diminta mengabaikan; Codex hanya punya aturan tertulis. Contoh perintah: "proses inbox saya", "tambah tugas untuk Jumat", "ringkasan uang bulan ini".

## 10. Pengaturan (`80_System/dashboard.toml`)
| Kunci | Arti |
|---|---|
| `lang`, `currency` | `en` atau `id`; kode mata uang untuk tampilan |
| `root`, `port` | folder vault relatif ke file ini; port web (restart setelah diubah) |
| `tasks`, `inbox`, `money`, `daily`, `daily_template` | letak data |
| `backups`, `history`, `ledger` | folder kunci file, database riwayat, database uang |
| `books` | buku keuangan |
| `exclude`, `private` | folder yang tidak didaftar; folder yang tidak pernah dibaca |
| `[move_to]` | tujuan tombol Inbox |
| `[[source]]` | satu bagian dashboard: `title`, `folder`, opsional `type`, `hide_status`, `limit` |

Kunci biasa harus ditulis sebelum `[tabel]` pertama. Path harus di dalam vault.

## 11. Perintah
| Perintah | Fungsi |
|---|---|
| `sb` / `sb tray` | server web, tanpa atau dengan ikon tray |
| `sb link` | link web berisi kunci |
| `sb state` | ringkasan JSON |
| `sb search "kata"` | cari |
| `sb history` | versi terbaru; lalu `sb restore '{"id":12}'` |
| `sb update` | file template yang punya versi baru |
| `sb task '{"text":"…","project":"…","due":"2026-02-01"}'` | tambah tugas |
| `sb capture '{"text":"…"}'` | tambah ke Inbox |
| `sb daily '{"p1":"…","p2":"…"}'` | buat note hari ini |
| `sb money '{"book":"Personal","type":"expense","amount":25000,"date":"2026-02-01","category":"makan","account":"tunai"}'` | catat uang |
| `sb report '{"book":"Personal","month":"2026-02"}'` | tulis laporan bulanan |
| `toggle`, `task_edit`, `task_delete`, `money_edit`, `money_delete`, `inbox`, `write` | dipakai dashboard; id atau baris diambil dari `sb state` |
| `backup`, `restore-backup`, `lock`, `unlock` | bagian 8 |

## 12. Update dan banyak komputer
- **Versi baru:** jalankan `init` versi baru pada vault, lalu setujui file yang berubah di *Update template*. Pengaturan, tugas, dan konteks tidak pernah ditawarkan untuk diganti.
- **Pindah:** `backup --encrypt` di komputer lama, `restore-backup` di komputer baru, lalu `init` pada folder itu.
- **Sinkron:** sinkronkan file Markdown; jangan ikutkan `*.db*`, `80_System/.key`, `80_System/Scripts`. Hindari mengedit tabel uang bulan yang sama di dua komputer sekaligus.

## 13. Masalah umum
| Masalah | Solusi |
|---|---|
| "buka link dari perintah: sb-dashboard link" | jalankan `sb link` lalu buka |
| Port sudah dipakai | ada salinan lain yang jalan, atau ubah `port` |
| Ikon tray tidak muncul di GNOME | aktifkan ekstensi AppIndicator |
| "fix this line in Markdown first" | perbaiki baris yang disebut di tabel uang |
| "file sudah berubah, muat ulang halaman" | muat ulang; file diedit dari tempat lain |
| Program tidak mau jalan setelah edit pengaturan | pesan menyebut barisnya; perbaiki dengan editor teks |
| Peringatan SmartScreen / macOS | binary belum ditandatangani: *Run anyway*; `xattr -d com.apple.quarantine sb-dashboard` |

## 14. Batasan
Satu pengguna. Belum ada aplikasi ponsel. Jumlah uang bilangan bulat. Riwayat tidak dipangkas. Windows dan macOS jauh lebih sedikit diuji daripada Linux. Belum ada audit keamanan dari pihak luar.
