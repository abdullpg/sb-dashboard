//! Baca, tulis aman, kunci, dan pintu tunggal semua aksi.
use crate::config::{e, Config, R};
use serde_json::Value;
use std::{fs, io::Write, path::Path};

/// hanya pemilik yang boleh membaca (Unix; di Windows mengikuti izin folder pengguna)
/// file baru yang sejak dibuat hanya bisa dibaca pemilik; gagal bila sudah ada
pub(crate) fn create_private(p: &Path) -> std::io::Result<fs::File> {
    let mut o = fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(p)
}

pub(crate) fn owner_only(p: &Path, mode: u32) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(p, fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = (p, mode);
}

pub(crate) fn read(p: &Path) -> R<String> {
    match fs::read_to_string(p) {
        Ok(s) => Ok(s),
        Err(x) if x.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(x) => Err(e(x)), // jangan anggap kosong: nanti isi asli tertimpa
    }
}

impl Config {
    /// satu-satunya jalur tulis, dipakai web dan CLI. None = aksi tak dikenal
    pub(crate) fn act(&self, name: &str, d: &Value) -> Option<R<()>> {
        let f: fn(&Self, &Value) -> R<()> = match name {
            "task" => Self::add_task,
            "toggle" => Self::toggle,
            "capture" => Self::capture,
            "money" => Self::add_money,
            "money_edit" => Self::edit_money,
            "money_delete" => Self::delete_money,
            "task_edit" => Self::edit_task,
            "task_delete" => Self::delete_task,
            "write" => Self::write_file,
            "inbox" => Self::inbox_move,
            "daily" => Self::new_daily,
            "restore" => Self::restore,
            "report" => Self::report,
            "update" => Self::apply_update,
            _ => return None,
        };
        // kunci antar-proses: server dan CLI bisa menulis bersamaan
        Some(self.lock().and_then(|_guard| f(self, d)))
    }

    pub(crate) fn lock(&self) -> R<fs::File> {
        let dir = self.root.join(&self.backups);
        fs::create_dir_all(&dir).map_err(e)?;
        let f = fs::File::create(dir.join(".lock")).map_err(e)?;
        f.lock().map_err(e)?;
        Ok(f)
    }

    pub(crate) fn save(&self, p: &Path, text: impl AsRef<[u8]>) -> R<()> {
        fs::create_dir_all(p.parent().ok_or("path")?).map_err(e)?;
        let perms = fs::metadata(p).ok().map(|m| m.permissions());
        if perms.is_some() {
            self.record(p, "edit")?;
        }
        let tmp = p.with_extension("md.tmp");
        let mut f = fs::File::create(&tmp).map_err(e)?;
        f.write_all(text.as_ref()).and_then(|_| f.sync_all()).map_err(e)?;
        if let Some(m) = perms { fs::set_permissions(&tmp, m).map_err(e)?; }
        fs::rename(&tmp, p).map_err(e)
    }
}
