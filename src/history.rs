//! Riwayat versi di SQLite (WAL, synchronous=FULL). Isi lama dicatat SEBELUM file ditimpa
//! atau dipindah; bila pencatatan gagal, penulisan dibatalkan. Markdown tetap sumber data.
use crate::{config::{e, Config, R}, store::owner_only};
use jiff::Zoned;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{fs, path::{Component, Path}, time::Duration};

impl Config {
    fn db(&self) -> R<Connection> {
        let path = self.root.join(&self.history);
        fs::create_dir_all(path.parent().ok_or("path")?).map_err(e)?;
        let db = Connection::open(&path).map_err(e)?;
        owner_only(&path, 0o600); // file -wal dan -shm mengikuti izin ini
        db.busy_timeout(Duration::from_secs(5)).map_err(e)?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS version(id INTEGER PRIMARY KEY, ts TEXT NOT NULL,
              path TEXT NOT NULL, action TEXT NOT NULL, content BLOB NOT NULL);").map_err(e)?;
        Ok(db)
    }

    pub(crate) fn record(&self, file: &Path, action: &str) -> R<()> {
        let content = fs::read(file).map_err(e)?;
        let rel = file.strip_prefix(&self.root).unwrap_or(file).to_string_lossy().replace('\\', "/");
        // ponytail: riwayat tak dipangkas; VACUUM/hapus manual bila sudah besar
        self.db()?.execute("INSERT INTO version(ts, path, action, content) VALUES (?1, ?2, ?3, ?4)",
            params![Zoned::now().strftime("%Y-%m-%d %H:%M:%S").to_string(), rel, action, content]).map_err(e)?;
        Ok(())
    }

    /// terbaru dulu
    pub(crate) fn versions(&self, limit: u32) -> R<Vec<Value>> {
        let db = self.db()?;
        let mut q = db.prepare("SELECT id, ts, path, action, length(content) FROM version ORDER BY id DESC LIMIT ?1").map_err(e)?;
        let rows = q.query_map([limit], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "time": r.get::<_, String>(1)?,
            "path": r.get::<_, String>(2)?, "action": r.get::<_, String>(3)?, "size": r.get::<_, i64>(4)?}))).map_err(e)?;
        rows.collect::<Result<_, _>>().map_err(e)
    }

    /// {"id": n}. Versi sekarang ikut dicatat oleh `save`, jadi restore bisa dibatalkan.
    pub(crate) fn restore(&self, d: &Value) -> R<()> {
        let id = d["id"].as_i64().ok_or("invalid version")?;
        let (path, content): (String, Vec<u8>) = self.db()?
            .query_row("SELECT path, content FROM version WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|_| "version not found")?;
        if !Path::new(&path).components().all(|c| matches!(c, Component::Normal(_))) {
            return Err("invalid version".into());
        }
        self.save(&self.root.join(path), content)
    }
}
