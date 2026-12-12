//! Ringkasan untuk web dan perintah `state`.
use crate::{config::{Config, R}, store::read};
use serde_json::{json, Value};
use std::fs;

impl Config {
    pub(crate) fn state(&self) -> R<Value> {
        // ringkasan uang menyinkronkan database, jadi perlu kunci yang sama dengan penulis
        let _guard = self.lock()?;
        let sections: Vec<Value> = self.source.iter().map(|s| {
            let items: Vec<Value> = self.notes(&s.folder)
                .filter(|n| s.kind.as_ref().is_none_or(|k| n["type"] == k.as_str()))
                .filter(|n| !s.hide_status.iter().any(|h| n["status"] == h.as_str()))
                .take(s.limit).collect();
            json!({"title": s.title, "items": items})
        }).collect();
        let mut tasks = self.tasks()?;
        tasks.sort_by_key(|t| t["done"] == true);
        let open = tasks.iter().filter(|t| t["done"] != true).count();
        tasks.truncate(open + 5);
        let money = self.books.iter().map(|b| self.totals(b)).collect::<R<Vec<_>>>()?;
                let mut inbox: Vec<Value> = self.notes(&self.inbox).collect();
        let inbox_count = inbox.len();
        inbox.truncate(20);
        for n in &mut inbox {
            let p = self.root.join(n["path"].as_str().unwrap_or(""));
            n["file"] = p.file_name().unwrap_or_default().to_string_lossy().into();
            n["preview"] = fs::read_to_string(&p).unwrap_or_default().chars().take(300).collect::<String>().into();
        }
        let priorities: Vec<String> = read(&self.daily_file())?.lines()
            .skip_while(|l| !l.starts_with("## Priorit"))
            .skip(1).take_while(|l| !l.starts_with("## "))
            .filter(|l| !l.trim().trim_end_matches('.').chars().all(|c| c.is_ascii_digit())) // baris kosong "2."
            .map(String::from).collect();
        Ok(json!({"tasks": tasks, "money": money, "sections": sections,
                  "inbox": inbox, "inbox_count": inbox_count, "recent": self.notes(".").take(8).collect::<Vec<_>>(),
                  "daily": self.daily_file().exists(), "lang": self.lang, "currency": self.currency, "priorities": priorities}))
    }
}
