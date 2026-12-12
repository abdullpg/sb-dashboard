//! Pindai, daftar, dan cari note.
use crate::config::Config;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

impl Config {
    pub(crate) fn walk(&self, dir: &Path, out: &mut Vec<(SystemTime, PathBuf)>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let (p, Ok(t)) = (entry.path(), entry.file_type()) else { continue };
            let rel = p.strip_prefix(&self.root).unwrap_or(&p);
            if entry.file_name().to_string_lossy().starts_with('.')
                || self.exclude.iter().any(|x| rel.starts_with(x)) || self.is_private(rel) { continue; }
            if t.is_dir() { self.walk(&p, out) }
            else if t.is_file() && p.extension().is_some_and(|x| x == "md") {
                let m = entry.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
                out.push((m, p));
            }
        }
    }

    /// note terbaru dulu
    pub(crate) fn notes<'a>(&'a self, folder: &str) -> impl Iterator<Item = Value> + 'a {
        let mut files = Vec::new();
        self.walk(&self.root.join(folder), &mut files);
        files.sort_by(|a, b| b.0.cmp(&a.0));
        files.into_iter().map(move |(_, p)| {
            let body = fs::read_to_string(&p).unwrap_or_default().replace("\r\n", "\n");
            let front = body.strip_prefix("---\n").and_then(|s| s.split_once("\n---")).map_or("", |x| x.0);
            let meta = |k: &str| front.lines()
                .find_map(|l| l.strip_prefix(k)?.strip_prefix(':'))
                .map_or("", |v| v.split('#').next().unwrap_or("").trim());
            let next = body.lines().find_map(|l| l.strip_prefix("**Next action:**")).map_or("", str::trim);
            json!({"name": p.file_stem().unwrap_or_default().to_string_lossy(),
                   "path": p.strip_prefix(&self.root).unwrap_or(&p).to_string_lossy().replace('\\', "/"),
                   "type": meta("type"), "status": meta("status"), "deadline": meta("deadline"), "next": next})
        })
    }

    /// "path:baris: isi", tidak peka huruf besar. Semua kata harus ada di note (atau nama filenya).
    /// Note terbaru dulu, paling banyak 40 baris, 5 per note.
    pub(crate) fn search(&self, query: &str) -> Vec<String> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();
        if words.is_empty() { return Vec::new(); }
        let mut files = Vec::new();
        self.walk(&self.root, &mut files);
        files.sort_by(|a, b| b.0.cmp(&a.0));
        // pindai paralel: cukup cepat untuk puluhan ribu note tanpa indeks yang harus dijaga
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
        let chunk = files.len().div_ceil(threads).max(1);
        std::thread::scope(|scope| {
            let parts: Vec<_> = files.chunks(chunk).map(|part| {
                let words = &words;
                scope.spawn(move || part.iter().flat_map(|(_, p)| self.matches(p, words)).take(40).collect::<Vec<_>>())
            }).collect();
            parts.into_iter().flat_map(|t| t.join().unwrap_or_default()).take(40).collect()
        })
    }

    fn matches(&self, p: &Path, words: &[String]) -> Vec<String> {
        let rel = p.strip_prefix(&self.root).unwrap_or(p).display().to_string().replace('\\', "/");
        let body = fs::read_to_string(p).unwrap_or_default();
        let (name, lower) = (rel.to_lowercase(), body.to_lowercase());
        if !words.iter().all(|w| name.contains(w) || lower.contains(w)) { return Vec::new(); }
        let mut out = Vec::new();
        if words.iter().any(|w| name.contains(w)) { out.push(rel.clone()); }
        for (i, line) in body.lines().enumerate() {
            let l = line.to_lowercase();
            if words.iter().any(|w| l.contains(w)) {
                // baris sangat panjang dipotong supaya hasil tetap terbaca
                let text: String = line.trim().chars().take(200).collect();
                out.push(format!("{rel}:{}: {text}", i + 1));
                if out.len() >= 5 { break; }
            }
        }
        out
    }
}
