//! Tangkap dan proses Inbox.
use crate::{config::{e, Config, R}, text::clean};
use jiff::Zoned;
use serde_json::{json, Value};
use std::{fs, io::Write, path::{Component, Path}};

impl Config {
    pub(crate) fn capture(&self, d: &Value) -> R<()> {
        let text: String = d["text"].as_str().unwrap_or("").trim().chars().take(20_000).collect();
        if text.is_empty() { return Err("note is empty".into()); }
        let dir = self.root.join(&self.inbox);
        fs::create_dir_all(&dir).map_err(e)?;
        let name = format!("{}.md", Zoned::now().strftime("%Y-%m-%d %H%M%S-%6f"));
        // create_new: tidak pernah menimpa
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(dir.join(name)).map_err(e)?;
        writeln!(f, "{text}").map_err(e)
    }

    /// pindahkan satu note Inbox; tidak pernah menimpa atau menghapus isi
    pub(crate) fn inbox_move(&self, d: &Value) -> R<()> {
        let name = d["name"].as_str().unwrap_or("");
        let mut parts = Path::new(name).components();
        if !matches!((parts.next(), parts.next()), (Some(Component::Normal(x)), None) if x == name) || !name.ends_with(".md") {
            return Err("invalid file name".into());
        }
        let src = self.root.join(&self.inbox).join(name);
        let body = fs::read_to_string(&src).map_err(|_| "note is no longer in the Inbox")?;
        let to = d["to"].as_str().unwrap_or("");
        let folder = self.move_to.get(if to == "task" { "archive" } else { to }).ok_or("unknown destination")?;
        let title: String = clean(&d["title"], 80).chars().filter(|c| !"/\\:*?\"<>|#^[]".contains(*c)).collect();
        let title = title.trim().trim_start_matches('.');
        let dir = self.root.join(folder);
        fs::create_dir_all(&dir).map_err(e)?;
        let dst = dir.join(if title.is_empty() || to == "task" { name.to_string() } else { format!("{title}.md") });
        if dst.exists() { return Err("a file with that name already exists there".into()); }
        if to == "task" {
            let first = body.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
            let text = if title.is_empty() { first } else { title };
            self.add_task(&json!({"text": text, "project": d["project"], "due": d["due"]}))?;
        }
        // hard_link gagal bila tujuan sudah ada, jadi aman dari balapan
        self.record(&src, "move")?;
        fs::hard_link(&src, &dst).map_err(e)?;
        fs::remove_file(&src).map_err(e)
    }
}
