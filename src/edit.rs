//! Baca dan ubah note atau config dari web. Tidak ada hapus file; versi lama masuk riwayat.
use crate::config::{self, e, Config, R};
use serde_json::{json, Value};
use std::{fs, path::{Component, Path, PathBuf}};

impl Config {
    /// hanya .md di dalam vault (bukan folder tersembunyi) dan dashboard.toml
    fn editable(&self, rel: &str) -> R<PathBuf> {
        let p = Path::new(rel);
        let normal = p.components().all(|c| matches!(c, Component::Normal(x) if !x.to_string_lossy().starts_with('.')));
        let kind = p.extension().is_some_and(|x| x == "md") || rel == "80_System/dashboard.toml";
        let private = self.private.iter().any(|x| p.starts_with(x));
        if rel.is_empty() || !normal || !kind || private { return Err("this file cannot be edited here".into()); }
        let full = self.root.join(p);
        // symlink tidak boleh membawa keluar dari vault
        let real = full.canonicalize().map_err(|_| "file not found")?;
        let root = self.root.canonicalize().map_err(e)?;
        // symlink menuju folder privat juga ditolak
        if !real.starts_with(&root) || self.private.iter().any(|x| real.starts_with(root.join(x))) { return Err("this file cannot be edited here".into()); }
        Ok(full)
    }

    pub(crate) fn open_file(&self, d: &Value) -> R<Value> {
        let rel = d["path"].as_str().unwrap_or("");
        let content = fs::read_to_string(self.editable(rel)?).map_err(e)?;
        Ok(json!({"path": rel, "content": content}))
    }

    /// {"path", "content", "expected": isi saat dibuka}
    pub(crate) fn write_file(&self, d: &Value) -> R<()> {
        let rel = d["path"].as_str().unwrap_or("");
        let path = self.editable(rel)?;
        let (Some(content), Some(expected)) = (d["content"].as_str(), d["expected"].as_str()) else {
            return Err("invalid data".into());
        };
        if fs::read_to_string(&path).map_err(e)? != expected {
            return Err("file changed, reload the page".into());
        }
        if rel == "80_System/dashboard.toml" {
            config::check(&path, content)?; // config rusak tidak boleh tersimpan
        }
        self.save(&path, content)
    }
}
