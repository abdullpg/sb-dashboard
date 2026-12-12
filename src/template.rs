//! Template tertanam: pemasangan awal dan update per file (selalu dengan konfirmasi).
//! Salinan template yang terpasang disimpan di `.template-base`, untuk membedakan
//! "template berubah" dari "file diubah pemilik".
use crate::{config::{e, Config, R}, store::read};
use serde_json::{json, Value};
use std::{fs, path::Path};

const BASE: &str = "80_System/.template-base";
/// berisi data pemilik: dibuat bila belum ada, tidak pernah ditawarkan update
const OWNED: &[&str] = &["80_System/dashboard.toml", "20_Work/Tasks/Tasks.md", "70_AI/Context/Context.md", "80_System/Docs/CHANGELOG.md"];

type Files = &'static [(&'static str, &'static str)];
macro_rules! files {
    ($dir:literal: $($f:literal),+ $(,)?) => {
        &[$(($f, include_str!(concat!("../template/", $dir, "/", $f)))),+]
    };
}
macro_rules! localized {
    ($lang:literal) => {
        files!($lang: "README.md", "INDEX.md", "Dashboard.md", "AI_INSTRUCTIONS.md", "AGENTS.md",
            "80_System/dashboard.toml", "80_System/Docs/SYSTEM.md", "80_System/Docs/RULES.md",
            "80_System/Docs/WORKFLOW.md", "80_System/Docs/DASHBOARD.md", "80_System/Docs/CHANGELOG.md",
            "80_System/Docs/GUIDE.md",
            "80_System/Templates/AI Handoff.md", "80_System/Templates/Book Note.md",
            "80_System/Templates/Daily.md", "80_System/Templates/Decision.md",
            "80_System/Templates/Knowledge Note.md", "80_System/Templates/Meeting.md",
            "80_System/Templates/Monthly Review.md", "80_System/Templates/Project.md",
            "80_System/Templates/Research.md", "80_System/Templates/Task.md", "80_System/Templates/Transaction.md",
            "80_System/Templates/Weekly Review.md", "80_System/Templates/Writing Draft.md",
            "20_Work/Tasks/Tasks.md", "70_AI/Context/Context.md")
    };
}
const EN: Files = localized!("en");
const ID: Files = localized!("id");
/// sama untuk semua bahasa
const SHARED: Files = files!("shared": ".gitignore", ".obsidian/templates.json", "80_System/Docs/Aktif.base",
    "CLAUDE.md", "GEMINI.md", ".claude/settings.json", "opencode.json", ".geminiignore");
/// dipasang ke .claude/skills (Claude Code, OpenCode) dan .agents/skills (Codex)
const SKILLS: Files = files!("shared/skills": "second-brain/SKILL.md", "second-brain-planning/SKILL.md",
    "second-brain-research/SKILL.md", "second-brain-review/SKILL.md", "second-brain-writing/SKILL.md",
    "second-brain-finance/SKILL.md", "second-brain-learning/SKILL.md", "second-brain-business/SKILL.md",
    "anti-slop/SKILL.md");
/// satu definisi per agen; format tiap alat dibuat oleh `agent`
const AGENTS: Files = files!("shared/agents": "librarian.md", "researcher.md", "editor.md", "planner.md",
    "finance.md", "strategist.md", "tutor.md", "critic.md");

fn agent(file: &str, source: &str, claude: bool) -> String {
    let source = source.replace("\r\n", "\n");
    let (front, body) = source.strip_prefix("---\n").and_then(|s| s.split_once("\n---\n")).unwrap_or(("", &source));
    let get = |k: &str| front.lines().find_map(|l| l.strip_prefix(k)).unwrap_or("").trim();
    let (name, read_only) = (file.trim_end_matches(".md"), get("access:") == "read");
    // string JSON = string YAML berkutip; deskripsi boleh memuat ": "
    let desc = serde_json::Value::from(get("description:")).to_string();
    let head = match (claude, read_only) {
        (true, true) => format!("name: {name}\ndescription: {}\ntools: Read, Grep, Glob", desc),
        (true, false) => format!("name: {name}\ndescription: {}", desc),
        (false, true) => format!("description: {}\nmode: subagent\npermissions:\n  - action: edit\n    resource: \"*\"\n    effect: deny\n  - action: shell\n    resource: \"*\"\n    effect: deny", desc),
        (false, false) => format!("description: {}\nmode: subagent", desc),
    };
    format!("---\n{head}\n---\n\nRead `AI_INSTRUCTIONS.md` first. Reply in the owner's language.\n{body}")
}

#[derive(Default)]
pub(crate) struct Tools { claude: bool, opencode: bool, codex: bool, gemini: bool }

impl Tools {
    pub(crate) fn parse(list: &str) -> R<Tools> {
        let mut t = Tools::default();
        for name in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            match name {
                "claude" => t.claude = true,
                "opencode" => t.opencode = true,
                "codex" => t.codex = true,
                "gemini" => t.gemini = true,
                "all" => t = Tools { claude: true, opencode: true, codex: true, gemini: true },
                "none" => {}
                x => return Err(format!("unknown tool: {x}")),
            }
        }
        Ok(t)
    }

    fn names(&self) -> String {
        [(self.claude, "claude"), (self.opencode, "opencode"), (self.codex, "codex"), (self.gemini, "gemini")]
            .iter().filter(|x| x.0).map(|x| x.1).collect::<Vec<_>>().join(",")
    }

    fn wants(&self, path: &str) -> bool {
        match path {
            "CLAUDE.md" => self.claude,
            "GEMINI.md" | ".geminiignore" => self.gemini,
            "opencode.json" => self.opencode,
            p if p.starts_with(".claude/agents/") || p == ".claude/settings.json" => self.claude,
            // OpenCode membaca .claude/skills juga
            p if p.starts_with(".claude/skills/") => self.claude || self.opencode,
            p if p.starts_with(".opencode/") => self.opencode,
            p if p.starts_with(".agents/") => self.codex,
            _ => true,
        }
    }
}

fn all(lang: &str, tools: &Tools) -> Vec<(String, String)> {
    let local = if lang == "id" { ID } else { EN };
    local.iter().chain(SHARED).map(|(p, b)| (p.to_string(), b.to_string()))
        .chain(SKILLS.iter().flat_map(|(p, b)| [(format!(".claude/skills/{p}"), b.to_string()), (format!(".agents/skills/{p}"), b.to_string())]))
        .chain(AGENTS.iter().flat_map(|(p, b)| [(format!(".claude/agents/{p}"), agent(p, b, true)), (format!(".opencode/agents/{p}"), agent(p, b, false))]))
        .filter(|(p, _)| tools.wants(p))
        .collect()
}

fn write(p: &Path, body: &str) -> R<()> {
    fs::create_dir_all(p.parent().ok_or("path")?).map_err(e)?;
    fs::write(p, body).map_err(e)
}

/// tulis file yang belum ada; kembalikan jumlahnya
pub(crate) fn install(vault: &Path, lang: &str, tools: &Tools) -> R<usize> {
    let mut added = 0;
    for (name, body) in all(lang, tools) {
        let (p, base) = (vault.join(&name), vault.join(BASE).join(&name));
        // sudah pernah dipasang lalu dihapus pemilik: jangan hidupkan lagi
        if !p.exists() && !base.exists() {
            write(&p, &body)?;
            added += 1;
        }
        if !base.exists() && read(&p)?.replace("\r\n", "\n") == body {
            write(&base, &body)?;
        }
    }
    write(&vault.join(BASE).join("tools"), &tools.names())?;
    Ok(added)
}

impl Config {
    fn template_files(&self) -> R<Vec<(String, String)>> {
        let names = read(&self.root.join(BASE).join("tools"))?;
        let tools = Tools::parse(if self.root.join(BASE).join("tools").exists() { names.trim() } else { "all" })?;
        Ok(all(&self.lang, &tools).into_iter().filter(|(p, _)| !OWNED.contains(&p.as_str())).collect())
    }

    /// file yang punya versi template baru: "new", "update", atau "conflict" (diubah pemilik juga)
    pub(crate) fn updates(&self) -> R<Vec<Value>> {
        let mut out = Vec::new();
        for (name, next) in self.template_files()? {
            let path = self.root.join(&name);
            let current = read(&path)?;
            let base = read(&self.root.join(BASE).join(&name))?;
            let plain = current.replace("\r\n", "\n");
            let state = if base == next || plain == next { continue }
                else if !path.exists() { "new" }
                else if plain == base { "update" }
                else { "conflict" };
            out.push(json!({"file": name, "state": state, "current": current, "next": next}));
        }
        Ok(out)
    }

    /// {"file": ..., "choice": "apply" | "keep", "current": isi yang dilihat pemilik}
    pub(crate) fn apply_update(&self, d: &Value) -> R<()> {
        let file = d["file"].as_str().unwrap_or("");
        // nama dicocokkan dengan daftar tertanam, jadi path dari request tidak dipakai bebas
        let (name, next) = self.template_files()?.into_iter().find(|(p, _)| p == file).ok_or("unknown template file")?;
        let path = self.root.join(&name);
        match d["choice"].as_str() {
            Some("apply") => {
                if d["current"].as_str().is_some_and(|seen| read(&path).is_ok_and(|now| now != seen)) {
                    return Err("file changed, reload the page".into());
                }
                self.save(&path, &next)?;
            }
            Some("keep") => {}
            _ => return Err("choice must be apply or keep".into()),
        }
        write(&self.root.join(BASE).join(&name), &next)
    }
}
