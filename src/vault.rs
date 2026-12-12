//! Brankas: backup vault yang konsisten (opsional terenkripsi) dan kunci folder privat.
//! Format enkripsi age, jadi hasilnya juga bisa dibuka dengan program `age` biasa.
use crate::{config::{e, Config, R}, store::{create_private, owner_only}};
use age::secrecy::SecretString;
use jiff::{Timestamp, Zoned};
use rusqlite::Connection;
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}};

fn encrypt(plain: &[u8], pass: &str) -> R<Vec<u8>> {
    let encryptor = age::Encryptor::with_user_passphrase(SecretString::from(pass.to_owned()));
    let mut out = Vec::new();
    let mut writer = encryptor.wrap_output(&mut out).map_err(e)?;
    writer.write_all(plain).map_err(e)?;
    writer.finish().map_err(e)?;
    Ok(out)
}

fn decrypt(data: &[u8], pass: &str) -> R<Vec<u8>> {
    let identity = age::scrypt::Identity::new(SecretString::from(pass.to_owned()));
    let mut reader = age::Decryptor::new(data).map_err(e)?
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(|_| "wrong passphrase or damaged file")?;
    let mut out = Vec::new();
    reader.read_to_end(&mut out).map_err(|_| "wrong passphrase or damaged file")?;
    Ok(out)
}

/// file biasa di bawah `dir` (rekursif). Symlink dikembalikan terpisah, tidak diikuti.
fn files(dir: &Path, out: &mut Vec<PathBuf>, links: &mut Vec<PathBuf>, skip: &dyn Fn(&Path) -> bool) -> R<()> {
    for entry in fs::read_dir(dir).map_err(e)? {
        let entry = entry.map_err(e)?;
        let (path, kind) = (entry.path(), entry.file_type().map_err(e)?);
        if skip(&path) { continue; }
        if kind.is_symlink() { links.push(path) }
        else if kind.is_dir() { files(&path, out, links, skip)? }
        else { out.push(path) }
    }
    Ok(())
}

/// hapus file sementara apa pun jalan keluarnya
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn append(tar: &mut tar::Builder<Vec<u8>>, name: &Path, data: &[u8]) -> R<()> {
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o600);
    header.set_mtime(Timestamp::now().as_second().max(0) as u64);
    tar.append_data(&mut header, name, data).map_err(e)
}

/// tulis ke file sementara, sinkronkan, lalu rename; hanya pemilik yang bisa membaca
fn write_private(path: &Path, data: &[u8]) -> R<()> {
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let _ = fs::remove_file(&part);
    let mut f = create_private(&part).map_err(e)?;
    f.write_all(data).and_then(|_| f.sync_all()).map_err(e)?;
    fs::rename(&part, path).map_err(e)
}

/// ekstrak ke folder yang belum berisi file apa pun
fn unpack(plain: &[u8], into: &Path) -> R<usize> {
    fs::create_dir_all(into).map_err(e)?;
    let (mut present, mut links) = (Vec::new(), Vec::new());
    files(into, &mut present, &mut links, &|_| false)?;
    if !present.is_empty() || !links.is_empty() {
        return Err(format!("{} is not empty", into.display()));
    }
    let mut archive = tar::Archive::new(plain);
    let mut count = 0;
    for entry in archive.entries().map_err(e)? {
        let mut entry = entry.map_err(e)?;
        if !entry.header().entry_type().is_file() || !entry.unpack_in(into).map_err(e)? {
            return Err("unsafe entry in archive".into());
        }
        count += 1;
    }
    Ok(count)
}

impl Config {
    /// salinan utuh vault ke folder tujuan di luar vault
    pub(crate) fn backup(&self, dest: &Path, pass: Option<&str>) -> R<(PathBuf, usize, bool)> {
        fs::create_dir_all(dest).map_err(e)?;
        let dest = dest.canonicalize().map_err(e)?;
        if dest.starts_with(self.root.canonicalize().map_err(e)?) {
            return Err("choose a folder outside the vault".into());
        }
        let _guard = self.lock()?; // tidak ada penulisan selama disalin
        let dbs = [self.root.join(&self.history), self.root.join(&self.ledger)];
        let private: Vec<PathBuf> = self.private.iter().map(|p| self.root.join(p)).collect();
        // tanpa enkripsi, isi privat yang masih terbuka tidak ikut
        let mut left_out = false;
        if pass.is_none() {
            for p in private.iter().filter(|p| p.exists()) {
                let (mut found, mut links) = (Vec::new(), Vec::new());
                files(p, &mut found, &mut links, &|_| false)?;
                left_out |= !found.is_empty();
            }
        }
        let skip = |p: &Path| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            name == ".git" || name == ".lock" || name == ".key" || name == ".once" || name == ".ping" || name.starts_with(".snapshot-") || name.starts_with("sb-dashboard")
                || name.ends_with(".part") || name.contains(".db") && dbs.iter().any(|d| p.parent() == d.parent()
                    && name.starts_with(&*d.file_name().unwrap_or_default().to_string_lossy()))
                || pass.is_none() && p.strip_prefix(&self.root).is_ok_and(|r| self.is_private(r))
        };
        let (mut list, mut links) = (Vec::new(), Vec::new());
        files(&self.root, &mut list, &mut links, &skip)?;
        let mut tar = tar::Builder::new(Vec::new());
        for f in &list {
            append(&mut tar, f.strip_prefix(&self.root).map_err(e)?, &fs::read(f).map_err(e)?)?;
        }
        let mut count = list.len();
        // database disalin lewat VACUUM INTO: utuh walau sedang dipakai (menyalin file WAL tidak aman)
        for db in dbs.iter().filter(|d| d.exists()) {
            // di dalam vault, 0600; VACUUM INTO menerima file kosong
            let snap = Temp(db.with_file_name(format!(".snapshot-{}.db", std::process::id())));
            let _ = fs::remove_file(&snap.0);
            create_private(&snap.0).map_err(e)?;
            Connection::open(db).and_then(|c| c.execute("VACUUM INTO ?1", [snap.0.to_string_lossy()])).map_err(e)?;
            append(&mut tar, db.strip_prefix(&self.root).map_err(e)?, &fs::read(&snap.0).map_err(e)?)?;
            count += 1;
        }
        let plain = tar.into_inner().map_err(e)?;
        let stamp = Zoned::now().strftime("%Y%m%d-%H%M%S");
        let (path, data) = match pass {
            Some(p) => (dest.join(format!("sb-backup-{stamp}.tar.age")), encrypt(&plain, p)?),
            None => (dest.join(format!("sb-backup-{stamp}.tar")), plain),
        };
        if path.exists() { return Err("a backup with this name already exists".into()); }
        write_private(&path, &data)?;
        Ok((path, count, left_out))
    }

    fn sealed(&self, folder: &str) -> PathBuf {
        self.root.join(format!("{folder}.age"))
    }

    /// enkripsi folder privat, verifikasi, baru hapus file aslinya
    pub(crate) fn seal(&self, pass: &str) -> R<usize> {
        let _guard = self.lock()?;
        let mut total = 0;
        for folder in &self.private {
            let dir = self.root.join(folder);
            let (mut list, mut links) = (Vec::new(), Vec::new());
            if dir.exists() { files(&dir, &mut list, &mut links, &|_| false)?; }
            if !links.is_empty() {
                return Err(format!("remove symlinks from {folder} first"));
            }
            if list.is_empty() { continue; }
            let target = self.sealed(folder);
            if target.exists() {
                return Err(format!("{folder}.age already exists: unlock it first"));
            }
            let mut tar = tar::Builder::new(Vec::new());
            let mut kept = Vec::new();
            for f in &list {
                let data = fs::read(f).map_err(e)?;
                append(&mut tar, f.strip_prefix(&dir).map_err(e)?, &data)?;
                kept.push(data);
            }
            let plain = tar.into_inner().map_err(e)?;
            write_private(&target, &encrypt(&plain, pass)?)?;
            if decrypt(&fs::read(&target).map_err(e)?, pass)? != plain {
                let _ = fs::remove_file(&target);
                return Err("verification failed, nothing was removed".into());
            }
            // hapus hanya yang tidak berubah sejak disalin
            for (f, data) in list.iter().zip(&kept) {
                if fs::read(f).map_err(e)? == *data {
                    fs::remove_file(f).map_err(e)?;
                    total += 1;
                }
            }
        }
        Ok(total)
    }

    /// kembalikan folder privat; arsip terenkripsi disimpan sebagai `.previous`
    pub(crate) fn unseal(&self, pass: &str) -> R<usize> {
        let _guard = self.lock()?;
        let mut total = 0;
        for folder in &self.private {
            let source = self.sealed(folder);
            if !source.exists() { continue; }
            let plain = decrypt(&fs::read(&source).map_err(e)?, pass)?;
            let dir = self.root.join(folder);
            total += unpack(&plain, &dir)?;
            owner_only(&dir, 0o700);
            fs::rename(&source, self.root.join(format!("{folder}.age.previous"))).map_err(e)?;
        }
        Ok(total)
    }
}

/// buka backup ke folder kosong
pub(crate) fn restore_backup(file: &Path, into: &Path, pass: Option<&str>) -> R<usize> {
    let data = fs::read(file).map_err(e)?;
    let plain = match pass { Some(p) => decrypt(&data, p)?, None => data };
    unpack(&plain, into)
}

fn ask_new_passphrase() -> R<String> {
    println!("There is no way to recover a forgotten passphrase.");
    let first = rpassword::prompt_password("New passphrase (10+ characters): ").map_err(e)?;
    if first.chars().count() < 10 { return Err("passphrase is too short".into()); }
    if rpassword::prompt_password("Repeat it: ").map_err(e)? != first { return Err("passphrases differ".into()); }
    Ok(first)
}

/// perintah `backup`, `restore-backup`, `lock`, `unlock`. Passphrase hanya lewat terminal.
pub(crate) fn command(c: &Config, cmd: &str, args: &[String]) -> R<()> {
    let ask = || rpassword::prompt_password("Passphrase: ").map_err(e);
    match cmd {
        "backup" => {
            let dest = args.iter().find(|a| !a.starts_with('-')).ok_or("usage: sb-dashboard backup <folder> [--encrypt]")?;
            let pass = if args.iter().any(|a| a == "--encrypt") { Some(ask_new_passphrase()?) } else { None };
            let (path, count, left_out) = c.backup(Path::new(dest), pass.as_deref())?;
            println!("Backup: {} ({count} files)", path.display());
            if left_out { println!("Private files were NOT included. Use --encrypt, or lock first."); }
        }
        "restore-backup" => {
            let [file, into] = args else { return Err("usage: sb-dashboard restore-backup <file> <empty folder>".into()) };
            let pass = if file.ends_with(".age") { Some(ask()?) } else { None };
            println!("Restored {} files into {into}", restore_backup(Path::new(file), Path::new(into), pass.as_deref())?);
        }
        "lock" => {
            let n = c.seal(&ask_new_passphrase()?)?;
            println!("Locked {n} private files. Deleted files may remain recoverable on disk; full-disk encryption covers that.");
        }
        "unlock" => println!("Unlocked {} private files.", c.unseal(&ask()?)?),
        _ => return Err("unknown command".into()),
    }
    Ok(())
}
