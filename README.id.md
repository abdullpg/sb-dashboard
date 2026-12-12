# sb-dashboard — Second Brain lokal

[English](README.md) · **Bahasa Indonesia**

Vault Markdown (cocok dengan Obsidian) untuk tugas, catatan, riset, tulisan, dan uang, dengan dashboard web kecil, ikon system tray, dan CLI dalam satu binary Rust.

- Data Anda berupa file `.md` di komputer sendiri. Server hanya mendengar di `127.0.0.1`.
- Tugas, Inbox, note harian, pencarian, keuangan, tema terang/gelap, bahasa Inggris dan Indonesia.
- CLI dan file instruksi untuk agen AI.
- Tulis atomik; setiap versi lama disimpan di riwayat SQLite (WAL) dan bisa dipulihkan.
- Uang: rekening dan saldo, transfer, sumber pemasukan, anggaran per kategori, target tabungan, tagihan rutin, tren 6 bulan, laporan bulanan.
- Tugas, transaksi, note, dan pengaturan bisa diubah dari dashboard.

**[Panduan lengkap](template/id/80_System/Docs/GUIDE.md)**

## Pasang

Unduh dari [Releases](https://github.com/abdullpg/sb-dashboard/releases), atau bangun dari sumber.
**Dari rilis:** unduh file untuk sistem Anda di halaman Releases, ekstrak, lalu:
```sh
./sb-dashboard init ~/SecondBrain --lang id          # tambah --autostart bila perlu
~/SecondBrain/80_System/Scripts/sb-dashboard tray
```
**Dari sumber** (butuh [Rust](https://rustup.rs) 1.89+):
```sh
./setup.sh ~/SecondBrain --lang id        # Linux, macOS
.\setup.ps1 ~\SecondBrain --lang id       # Windows PowerShell
```
Buka link yang dicetak program (`sb-dashboard link` menampilkannya lagi). Cukup sekali per browser.

`init` tanpa opsi di terminal akan bertanya: folder (default `~/SecondBrain`), bahasa (`--lang`), agen AI (`--tools claude,opencode,codex,gemini`), git lokal (`--git`, tanpa commit atau push otomatis), dan jalan saat login (`--autostart`). File yang sudah ada tidak ditimpa.

## Windows dan macOS
**Windows** (PowerShell, di folder hasil ekstrak rilis):
```powershell
.\sb-dashboard.exe init $HOME\SecondBrain --lang id --autostart
& "$HOME\SecondBrain\80_System\Scripts\sb-dashboard.exe" tray
```
SmartScreen memperingatkan program tanpa tanda tangan: *More info* → *Run anyway*.

**macOS**: pakai rilis, atau bangun dengan `xcode-select --install`, [Rust](https://rustup.rs), lalu `./setup.sh ~/SecondBrain --lang id`. Jalankan `~/SecondBrain/80_System/Scripts/sb-dashboard tray`.

## Pindah komputer
`sb-dashboard backup <folder> --encrypt` di komputer lama, `sb-dashboard restore-backup <file> <folder kosong>` di komputer baru, lalu `init` pada folder itu untuk memasang program sesuai sistemnya. Untuk sinkron terus-menerus, sinkronkan file Markdown saja; jangan ikutkan `*.db*`, `.key`, dan `80_System/Scripts`. Tiap komputer membangun `money.db` dari tabelnya.

## Data banyak
Pencarian mewajibkan semua kata yang diketik (urutan bebas) dan memindai paralel, tanpa indeks yang harus dijaga. Diukur di Linux 12 thread: sekitar 30 sampai 60 ms pada 20.000 note (85 MB). Disk lambat, inti sedikit, atau antivirus akan membuatnya lebih lambat.

## Update
Pasang versi baru lalu jalankan `init` lagi. File yang berubah muncul di **Update template** pada dashboard (atau `sb-dashboard update`), dibandingkan dan disetujui satu per satu. Pengaturan, tugas, dan file konteks tidak pernah ditawarkan untuk diganti.

Tray di Linux butuh StatusNotifierItem (KDE, atau GNOME + AppIndicator). Binary rilis belum ditandatangani, jadi Windows dan macOS akan memberi peringatan saat pertama dijalankan.

## Letak data
Note dan tugas berupa Markdown. Uang disimpan di `60_Money/money.db` (SQLite) dengan tabel Markdown bulanan yang selaras dua arah: edit di Obsidian ikut terbaca, dan database bisa dibangun ulang dari tabel. Riwayat ada di `80_System/history.db` dan tidak bisa dibangun ulang, jadi ikutkan dalam backup. Jangan taruh database di drive jaringan atau disinkronkan saat program jalan.

## Folder privat
Taruh yang tidak boleh disentuh AI di `99_Private/`. Dashboard dan CLI tidak memindai, mencari, menampilkan, atau mengeditnya, dan git mengabaikannya. Claude Code dan OpenCode diatur untuk minta izin dulu; Gemini CLI diminta mengabaikan; Codex hanya mendapat aturan tertulis. Ini pagar, bukan enkripsi: program atau perintah shell yang jalan sebagai Anda tetap bisa membacanya. Password dan kunci tetap di password manager.

## Backup dan brankas
```sh
sb-dashboard backup /folder/di/luar/vault --encrypt   # salinan utuh, termasuk database
sb-dashboard restore-backup <file> <folder kosong>
sb-dashboard lock      # enkripsi 99_Private menjadi 99_Private.age
sb-dashboard unlock
```
Enkripsi memakai format [age](https://age-encryption.org); sandi hanya diketik di terminal. **Sandi yang lupa tidak bisa dipulihkan.** Selama terkunci, note privat tidak terlihat di Obsidian maupun program lain; setelah dibuka kembali menjadi file biasa. File asli dihapus hanya setelah hasil enkripsinya didekripsi ulang dan cocok; sisa data di disk mungkin masih bisa dipulihkan, jadi pakai juga enkripsi disk. Tanpa `--encrypt`, file privat yang masih terbuka tidak ikut di backup.

Selain itu semuanya tetap Markdown biasa dan bisa dibuka di Obsidian.

## Keamanan
Server hanya mendengar di `127.0.0.1` dan meminta kunci akses di `80_System/.key` yang hanya bisa Anda baca, jadi user lain di komputer ini tidak bisa membuka data Anda. Program yang jalan sebagai Anda tetap bisa. Jangan diekspos ke jaringan.

## Lisensi
[GNU AGPL-3.0-only](LICENSE). Bebas dipakai dan diubah. Bila Anda menyebarkannya, atau membiarkan orang lain memakai versi yang diubah lewat jaringan, sumbernya wajib dibuka dengan lisensi yang sama. Tanpa garansi. Lisensi berlaku untuk programnya; catatan di vault tetap milik Anda.

Font bawaan: [Literata](ui/fonts/OFL-Literata.txt) dan [IBM Plex Sans](ui/fonts/OFL-IBMPlexSans.txt), SIL Open Font License 1.1.
