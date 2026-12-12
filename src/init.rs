//! `init <folder>`: buat vault baru dari template yang tertanam. Tidak menimpa file yang ada.
use crate::config::{load, Config};
use crate::{config::{e, R}, template::{self, Tools}};
use std::{env, fs, io::{self, IsTerminal, Write}, path::{Path, PathBuf}};

const DIRS: &str = "00_Inbox 10_Self/Identity 10_Self/Goals 10_Self/Habits 10_Self/Decisions 10_Self/Learning \
10_Self/Journal/Daily 10_Self/Journal/Weekly 10_Self/Journal/Monthly 10_Self/Journal/Yearly 20_Work/Projects \
20_Work/Business/Ideas 20_Work/Business/Market 20_Work/Business/Clients 20_Work/Business/Operations \
30_Knowledge/Maps 30_Knowledge/Notes 30_Knowledge/Sources/Books 30_Knowledge/Sources/Courses \
30_Knowledge/Sources/Articles 40_Research/Active 40_Research/Completed 40_Research/Library 50_Writing/Ideas \
50_Writing/Drafts 50_Writing/Published 50_Writing/Reference 60_Money/Personal/Transactions \
60_Money/Personal/Budgets 60_Money/Personal/Planning 60_Money/Personal/Reports 60_Money/Business/Transactions \
60_Money/Business/Reports 70_AI/Handoffs 70_AI/Logs 70_AI/Prompts 80_System/Scripts 80_System/Backups 90_Archive 99_Private";

const USAGE: &str = "usage: sb-dashboard init [folder] [--lang en|id] [--tools claude,opencode,codex,gemini|all|none] [--git] [--autostart]";

/// ~/SecondBrain
fn default_dir() -> String {
    let home = env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    home.join("SecondBrain").display().to_string()
}

/// tulis pengecualian ke .git/info/exclude (.gitignore milik pemilik tidak disentuh).
/// None = config tak terbaca atau exclude gagal ditulis: jangan commit apa pun.
pub(crate) fn protect(vault: &Path) -> Option<Config> {
    let c = load(&vault.join("80_System/dashboard.toml")).ok()?;
    // aturan dan pemeriksaan memakai path relatif ke repo, jadi root config harus folder itu juga
    if c.root.canonicalize().ok()? != vault.canonicalize().ok()? {
        return None;
    }
    let mut rules = vec!["80_System/.key".to_string(), "80_System/.once".into(), "80_System/.ping".into(),
        "*.db".into(), "*.db-*".into(), ".snapshot-*".into(), format!("/{}*", c.history), format!("/{}*", c.ledger)];
    for p in &c.private {
        rules.extend([format!("/{p}/"), format!("/{p}.age*")]);
    }
    let file = vault.join(".git/info/exclude");
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    std::fs::create_dir_all(vault.join(".git/info")).ok()?;
    std::fs::write(&file, format!("{old}\n{}\n", rules.join("\n"))).ok()?;
    Some(c)
}

/// periksa apa yang benar-benar ter-stage, bukan hanya aturannya: "!" di .gitignore,
/// beda huruf besar/kecil, atau nama berkarakter khusus bisa meloloskan file
pub(crate) fn staged_safe(vault: &Path, c: &Config) -> bool {
    // yang sudah ter-stage dan yang akan ikut `add -A`, supaya bisa dicek sebelum objek ditulis
    let list = ["ls-files", "-z", "--cached", "--others", "--exclude-standard"];
    let Ok(out) = std::process::Command::new("git").arg("-C").arg(vault).args(list).output() else { return false };
    out.status.success() && out.stdout.split(|b| *b == 0).all(|raw| {
        let path = String::from_utf8_lossy(raw).to_lowercase();
        let secret = ["80_system/.key", "80_system/.once", "80_system/.ping"].contains(&path.as_str())
            || path.ends_with(".db") || path.contains(".db-")
            || [&c.history, &c.ledger].iter().any(|d| path.starts_with(&d.to_lowercase()))
            || c.private.iter().any(|p| path.starts_with(&format!("{}.age", p.to_lowercase())));
        !secret && !c.is_private(Path::new(&path))
    })
}

/// repo lokal dan commit awal; tidak ada commit otomatis atau push sesudahnya
fn git(vault: &Path) {
    if vault.join(".git").exists() {
        return println!("git: already a repository, left as is");
    }
    let run = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(vault).args(args).status().is_ok_and(|s| s.success());
    let Some(c) = run(&["init", "-q"]).then(|| protect(vault)).flatten() else {
        return println!("git: nothing committed (git missing, or dashboard.toml cannot be read).");
    };
    if !staged_safe(vault, &c) {
        return println!("git: nothing committed, because private files would be included. Check .gitignore.");
    }
    if !run(&["add", "-A"]) {
        return println!("git: could not add files, nothing committed.");
    }
    if !staged_safe(vault, &c) {
        run(&["rm", "-r", "-q", "--cached", "."]);
        return println!("git: nothing committed, because private files would be included. Check .gitignore.");
    }
    if run(&["commit", "-qm", "New Second Brain vault"]) {
        println!("git: local history started. Keep it private: the vault holds personal data.");
    } else {
        println!("git: could not finish (is git installed, with user.name and user.email set?)");
    }
}

fn ask(question: &str, default: &str) -> R<String> {
    print!("{question} [{default}]: ");
    io::stdout().flush().map_err(e)?;
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(e)?;
    Ok(match line.trim() { "" => default.into(), x => x.to_lowercase() })
}

pub(crate) fn run(args: Vec<String>) -> R<()> {
    let (mut dir, mut lang, mut tools, mut auto, mut history) = (None, None, None, false, false);
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lang" => lang = Some(args.next().ok_or(USAGE)?),
            "--tools" => tools = Some(args.next().ok_or(USAGE)?),
            "--autostart" => auto = true,
            "--git" => history = true,
            x if !x.starts_with('-') && dir.is_none() => dir = Some(PathBuf::from(x)),
            x => return Err(format!("unknown argument: {x}\n{USAGE}")),
        }
    }
        // tanpa flag di terminal: tanya satu per satu
    if lang.is_none() && tools.is_none() && io::stdin().is_terminal() {
        println!("Second Brain setup. Press Enter to keep the value in brackets.\n");
        if dir.is_none() {
            println!("Where should your notes live? An existing folder is fine, nothing gets overwritten.");
            let mut answer = String::new();
            print!("Folder [{}]: ", default_dir());
            io::stdout().flush().map_err(e)?;
            io::stdin().read_line(&mut answer).map_err(e)?;
            if !answer.trim().is_empty() { dir = Some(PathBuf::from(answer.trim())); }
        }
        lang = Some(ask("Language: en (English) or id (Bahasa Indonesia)", "en")?);
        println!("\nAI agents to set up (instructions, skills and helper agents):\n  claude    Claude Code\n  opencode  OpenCode\n  codex     OpenAI Codex\n  gemini    Gemini CLI\n  all / none. AGENTS.md is always added for other tools.");
        tools = Some(ask("Tools, comma separated", "all")?);
        if !history {
            println!("\nGit keeps a local history of your notes. Nothing is committed or pushed automatically later.");
            history = ask("Start a local git repository? y/n", "n")?.starts_with('y');
        }
        if !auto {
            println!("\nStart at login adds a tray icon and keeps the dashboard running.");
            auto = ask("Start at login? y/n", "n")?.starts_with('y');
        }
    }
    let dir = dir.unwrap_or_else(|| default_dir().into());
    let lang = lang.unwrap_or_else(|| "en".into());
    if !["en", "id"].contains(&lang.as_str()) { return Err("--lang needs en or id".into()); }
    let tools = Tools::parse(tools.as_deref().unwrap_or("all"))?;

    fs::create_dir_all(&dir).map_err(e)?;
    let vault = std::path::absolute(&dir).map_err(e)?;
    for d in DIRS.split_whitespace() {
        fs::create_dir_all(vault.join(d)).map_err(e)?;
    }
    // hanya folder privat yang dikunci; izin folder lain milik pengguna
    crate::store::owner_only(&vault.join("99_Private"), 0o700);
    let added = template::install(&vault, &lang, &tools)?;
    let bin = vault.join("80_System/Scripts").join(format!("sb-dashboard{}", env::consts::EXE_SUFFIX));
    let me = env::current_exe().map_err(e)?;
    if me.canonicalize().ok() != bin.canonicalize().ok() {
        // tulis ke file sementara lalu rename, supaya binary yang sedang jalan bisa diganti
        let tmp = bin.with_extension("new");
        fs::copy(&me, &tmp).map_err(e)?;
        fs::rename(&tmp, &bin).map_err(e)?;
    }
    if history {
        git(&vault);
    }
    if auto {
        println!("Autostart file: {}", autostart(&bin)?.display());
    }
    println!("\nReady in {} ({added} new files).
  00-90 folders     your notes: inbox, self, work, knowledge, research, writing, money, AI, system
  Dashboard.md      overview inside Obsidian
  AI_INSTRUCTIONS   the rules every AI agent follows
  80_System         settings (dashboard.toml), templates, guides, this program

Run:     \"{}\"        then open the link it prints (again any time: add the word link)
Tray:    add the word tray after the command
Updates: after installing a newer version, run init again, then review each changed file in the dashboard", vault.display(), bin.display());
    Ok(())
}

/// jalankan `sb-dashboard tray` saat login
fn autostart(bin: &Path) -> R<PathBuf> {
    let var = |k: &str| env::var_os(k).map(PathBuf::from).ok_or(format!("{k} is not set"));
    let bin = bin.to_str().filter(|s| !s.contains(['"', '\n'])).ok_or("unsupported characters in path")?;
    let (file, body) = if cfg!(windows) {
        (var("APPDATA")?.join(r"Microsoft\Windows\Start Menu\Programs\Startup\sb-dashboard.cmd"),
         format!("@start \"\" /min \"{bin}\" tray\r\n"))
    } else if cfg!(target_os = "macos") {
        let bin = bin.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        (var("HOME")?.join("Library/LaunchAgents/io.sb-dashboard.plist"),
         format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>io.sb-dashboard</string>\n<key>ProgramArguments</key><array><string>{bin}</string><string>tray</string></array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n"))
    } else {
        let config = var("XDG_CONFIG_HOME").or_else(|_| var("HOME").map(|h| h.join(".config")))?;
        (config.join("autostart/sb-dashboard.desktop"),
         format!("[Desktop Entry]\nType=Application\nName=Second Brain\nExec=\"{bin}\" tray\nTerminal=false\n"))
    };
    fs::create_dir_all(file.parent().ok_or("path")?).map_err(e)?;
    fs::write(&file, body).map_err(e)?;
    Ok(file)
}
