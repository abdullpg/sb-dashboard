//! Note harian dari template.
use crate::{config::{e, Config, R}, store::read, text::{clean, today}};
use serde_json::Value;
use std::{fs, io::Write, path::PathBuf};

impl Config {
    pub(crate) fn daily_file(&self) -> PathBuf {
        self.root.join(&self.daily).join(format!("{}.md", today()))
    }

    pub(crate) fn new_daily(&self, d: &Value) -> R<()> {
        let today = today().to_string();
        let mut body = read(&self.root.join(&self.daily_template))?;
        if body.is_empty() { body = "---\ntype: daily\n---\n# {{date:YYYY-MM-DD}}\n\n## Priorities (max 3)\n1. \n2. \n3. \n".into(); }
        let mut lines: Vec<String> = body.replace("{{date:YYYY-MM-DD}}", &today).split('\n').map(String::from).collect();
        for (mark, key) in [("1.", "p1"), ("2.", "p2"), ("3.", "p3")] {
            if let Some(l) = lines.iter_mut().find(|l| l.trim() == mark) {
                *l = format!("{mark} {}", clean(&d[key], 200));
            }
        }
        let p = self.daily_file();
        fs::create_dir_all(p.parent().ok_or("path")?).map_err(e)?;
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(p)
            .map_err(|_| "today's note already exists")?;
        f.write_all(lines.join("\n").as_bytes()).map_err(e)
    }
}
