//! Daftar tugas (satu file Markdown).
use crate::{config::{Config, R}, store::read, text::{clean, date, day, today}};
use serde_json::{json, Value};

pub(crate) fn is_task(line: &str) -> Option<(bool, &str)> {
    let t = line.trim_start().strip_prefix("- [")?;
    let done = match t.chars().next()? { ' ' => false, 'x' | 'X' => true, _ => return None };
    Some((done, t[1..].strip_prefix("] ")?))
}

impl Config {
    pub(crate) fn tasks(&self) -> R<Vec<Value>> {
        let (mut out, mut comment) = (Vec::new(), false);
        for (n, line) in read(&self.root.join(&self.tasks))?.split('\n').enumerate() {
            if line.contains("<!--") { comment = true; }
            if let (false, Some((done, text))) = (comment, is_task(line)) {
                out.push(json!({"n": n, "line": line, "done": done, "text": text}));
            }
            if line.contains("-->") { comment = false; }
        }
        Ok(out)
    }

    pub(crate) fn add_task(&self, d: &Value) -> R<()> {
        let mut text = clean(&d["text"], 300);
        if text.is_empty() { return Err("task is empty".into()); }
        let project = clean(&d["project"], 80);
        let project = project.trim_matches(|c| c == '[' || c == ']');
        if !project.is_empty() { text += &format!(" [[{project}]]"); }
        if d["due"].as_str().is_some_and(|s| !s.is_empty()) { text += &format!(" 📅 {}", day(&d["due"])?); }
        let p = self.root.join(&self.tasks);
        let body = read(&p)?;
        let mut lines: Vec<String> = body.split('\n').map(String::from).collect();
        let at = match lines.iter().position(|l| l.trim_end() == "## Next actions") {
            Some(i) => i + 1,
            None => { lines.push("## Next actions".into()); lines.len() }
        };
        lines.insert(at, format!("- [ ] {text}"));
        self.save(&p, &lines.join("\n"))
    }

    /// baris tugas yang dilihat pemilik harus masih sama
    fn task_line(&self, d: &Value) -> R<(Vec<String>, usize)> {
        let body = read(&self.root.join(&self.tasks))?;
        let lines: Vec<String> = body.split('\n').map(String::from).collect();
        let n = d["n"].as_u64().ok_or("invalid line")? as usize;
        match (lines.get(n), d["line"].as_str()) {
            (Some(l), Some(old)) if l == old && is_task(old).is_some() => Ok((lines, n)),
            _ => Err("file changed, reload the page".into()),
        }
    }

    pub(crate) fn edit_task(&self, d: &Value) -> R<()> {
        let (mut lines, n) = self.task_line(d)?;
        // bukan tabel, jadi `|` boleh; cukup satu baris
        let text: String = d["text"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ")
            .chars().take(400).collect();
        if text.is_empty() { return Err("task is empty".into()); }
        let old = lines[n].clone();
        let keep = old.find("] ").ok_or("invalid line")? + 2;
        lines[n] = format!("{}{text}{}", &old[..keep], if old.ends_with('\r') { "\r" } else { "" });
        self.save(&self.root.join(&self.tasks), lines.join("\n"))
    }

    pub(crate) fn delete_task(&self, d: &Value) -> R<()> {
        let (mut lines, n) = self.task_line(d)?;
        lines.remove(n);
        self.save(&self.root.join(&self.tasks), lines.join("\n"))
    }

    pub(crate) fn toggle(&self, d: &Value) -> R<()> {
        let p = self.root.join(&self.tasks);
        let body = read(&p)?;
        let mut lines: Vec<String> = body.split('\n').map(String::from).collect();
        let n = d["n"].as_u64().ok_or("invalid line")? as usize;
        let old = d["line"].as_str().ok_or("invalid line")?;
        let done = match (lines.get(n), is_task(old)) {
            (Some(l), Some((done, _))) if l == old => done,
            _ => return Err("file changed, reload the page".into()),
        };
        let today = today();
        let (old, eol) = match old.strip_suffix('\r') { Some(x) => (x, "\r"), None => (old, "") };
        let new = if done {
            let mut s = old.replacen("- [x]", "- [ ]", 1).replacen("- [X]", "- [ ]", 1);
            if let Some(i) = s.find(" ✅ ") {
                let start = i + " ✅ ".len();
                if s.get(start..start + 10).is_some_and(|x| date(x).is_some()) {
                    s.replace_range(i..start + 10, "");
                }
            }
            s
        } else {
            format!("{} ✅ {today}", old.replacen("- [ ]", "- [x]", 1))
        };
        lines[n] = new + eol;
        self.save(&p, &lines.join("\n"))
    }
}
