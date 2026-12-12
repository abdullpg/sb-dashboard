use std::path::Path;
use crate::config::load;
use crate::config::Config;
use crate::text::today;
use serde_json::json;
use std::fs;

#[test]
fn writes_are_safe() {
    let root = std::env::temp_dir().join(format!("sbd-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let c: Config = toml::from_str("root='.'\nport=1\ntasks='T.md'\ninbox='in'\nbackups='bak'\nmoney='m'\nbooks=['Personal']\nexclude=[]").unwrap();
    let c = Config { root: root.clone(), ..c };
    fs::write(root.join("T.md"), "# T\n\n## Next actions\n<!-- - [ ] contoh -->\n").unwrap();
    c.add_task(&json!({"text": "a|b\nc", "project": "X", "due": "2026-12-20"})).unwrap();
    let t = c.tasks().unwrap();
    assert_eq!(t.len(), 1);
    assert_eq!(t[0]["text"], "a/b c [[X]] 📅 2026-12-20");
    c.toggle(&t[0]).unwrap();
    assert!(c.toggle(&t[0]).is_err(), "baris basi harus ditolak");
    c.toggle(&c.tasks().unwrap()[0]).unwrap();
    assert_eq!(c.tasks().unwrap()[0]["line"], t[0]["line"]);
    let row = json!({"book": "Personal", "type": "expense", "amount": "25000", "date": today().to_string()});
    c.add_money(&row).unwrap();
    c.add_money(&row).unwrap();
    assert_eq!(c.totals("Personal").unwrap()["expense"], 50000);
    for (k, v) in [("book", "../x"), ("amount", "-1"), ("date", "../../x")] {
        let mut bad = row.clone();
        bad[k] = v.into();
        assert!(c.add_money(&bad).is_err(), "{k}={v}");
    }
    c.capture(&json!({"text": "ide"})).unwrap();
    assert_eq!(c.notes("in").count(), 1);
    // riwayat: versi lama tercatat dan bisa dipulihkan, pemulihan pun bisa dibatalkan
    let tasks_now = fs::read_to_string(root.join("T.md")).unwrap();
    let oldest = c.versions(100).unwrap().into_iter().rfind(|v| v["path"] == "T.md").unwrap();
    c.act("restore", &json!({"id": oldest["id"]})).unwrap().unwrap();
    assert!(!fs::read_to_string(root.join("T.md")).unwrap().contains("a/b c"));
    let undo = c.versions(1).unwrap()[0]["id"].clone();
    c.act("restore", &json!({"id": undo})).unwrap().unwrap();
    assert_eq!(fs::read_to_string(root.join("T.md")).unwrap(), tasks_now);
    assert!(c.restore(&json!({"id": 999999})).is_err());
    assert!(c.act("hapus", &json!({})).is_none());
    c.act("money", &json!({"book": "Personal", "type": "income", "amount": 7, "date": "2026-01-02"})).unwrap().unwrap();
    assert!(c.search("A/B C").iter().any(|l| l.starts_with("T.md:")));
    assert!(c.search("tidakada").is_empty());
    fs::write(root.join("multi.md"), "sensor kelembapan\nuntuk kebun\n").unwrap();
    assert_eq!(c.search("KEBUN sensor").len(), 2, "kata di baris berbeda");
    assert!(c.search("sensor pesawat").is_empty());
    fs::remove_file(root.join("multi.md")).unwrap();
    let item = |to: &str, name: &str, title: &str| json!({"to": to, "name": name, "title": title});
    fs::write(root.join("in/a.md"), "beli kabel\n").unwrap();
    fs::write(root.join("in/b.md"), "konsep\n").unwrap();
    for bad in ["../T.md", "/etc/passwd", "x/a.md", "a.txt"] {
        assert!(c.inbox_move(&item("archive", bad, "")).is_err(), "{bad}");
    }
    c.inbox_move(&item("task", "a.md", "")).unwrap();
    assert!(c.tasks().unwrap().iter().any(|t| t["text"] == "beli kabel"));
    assert!(root.join("90_Archive/Inbox/a.md").exists() && !root.join("in/a.md").exists());
    c.inbox_move(&item("knowledge", "b.md", "../Ide: Bagus")).unwrap();
    assert!(root.join("30_Knowledge/Notes/Ide Bagus.md").exists());
    fs::write(root.join("in/b.md"), "lain").unwrap();
    assert!(c.inbox_move(&item("knowledge", "b.md", "Ide Bagus")).is_err(), "tidak boleh menimpa");
    assert_eq!(fs::read_to_string(root.join("30_Knowledge/Notes/Ide Bagus.md")).unwrap(), "konsep\n");
    c.new_daily(&json!({"p1": "fokus"})).unwrap();
    assert!(c.new_daily(&json!({})).is_err());
    assert_eq!(c.state().unwrap()["priorities"][0], "1. fokus");
    assert_eq!(c.state().unwrap()["priorities"].as_array().unwrap().len(), 1);
    assert_eq!(c.totals("Personal").unwrap()["categories"][0][1], 50000);
    // update template: pasang, ubah, lalu konfirmasi per file
    let v = root.join("vault");
    let tools = crate::template::Tools::parse("claude").unwrap();
    assert!(crate::template::install(&v, "en", &tools).unwrap() > 20);
    let critic = fs::read_to_string(v.join(".claude/agents/critic.md")).unwrap();
    assert!(critic.starts_with("---\nname: critic\ndescription: ") && critic.contains("tools: Read, Grep, Glob"));
    assert!(v.join(".claude/skills/anti-slop/SKILL.md").exists() && !v.join("GEMINI.md").exists() && !v.join(".agents").exists());
    let u: Config = toml::from_str("root='.'\nport=1\ntasks='T.md'\ninbox='in'\nbackups='bak'\nmoney='m'\nbooks=[]\nexclude=[]").unwrap();
    let u = Config { root: v.clone(), ..u };
    assert!(u.updates().unwrap().is_empty());
    // simulasi versi lama terpasang: base dan file berisi teks lama
    fs::write(v.join("README.md"), "old\n").unwrap();
    fs::write(v.join("80_System/.template-base/README.md"), "old\n").unwrap();
    fs::write(v.join("INDEX.md"), "mine\n").unwrap();
    fs::write(v.join("80_System/.template-base/INDEX.md"), "old\n").unwrap();
    fs::write(v.join("AGENTS.md"), "my edit, template unchanged\n").unwrap();
    let states: Vec<String> = u.updates().unwrap().iter().map(|x| format!("{} {}", x["state"].as_str().unwrap(), x["file"].as_str().unwrap())).collect();
    assert_eq!(states, ["update README.md", "conflict INDEX.md"]);
    assert!(u.apply_update(&json!({"file": "../T.md", "choice": "apply"})).is_err());
    assert!(u.apply_update(&json!({"file": "README.md", "choice": "apply", "current": "stale"})).is_err());
    u.apply_update(&json!({"file": "README.md", "choice": "apply", "current": "old\n"})).unwrap();
    u.apply_update(&json!({"file": "INDEX.md", "choice": "keep"})).unwrap();
    assert!(u.updates().unwrap().is_empty());
    assert_eq!(fs::read_to_string(v.join("INDEX.md")).unwrap(), "mine\n");
    assert!(fs::read_to_string(v.join("README.md")).unwrap().starts_with("# "));
    // rekening, transfer, target, tagihan
    let m: Config = toml::from_str("root='.'\nport=1\ntasks='T.md'\ninbox='in'\nbackups='bak'\nmoney='m2'\nledger='m2/money.db'\nbooks=['Personal']\nexclude=[]\n[[account]]\nname='bank'\nopening=1000\n[[account]]\nname='tunai'\n[[goal]]\nname='darurat'\ntarget=5000\naccount='bank'\n[[recurring]]\nname='Internet'\namount=300\nday=31\n[category_budget.Personal]\nmakan=500").unwrap();
    let m = Config { root: root.clone(), ..m };
    let tx = |kind: &str, cat: &str, acc: &str, amount: u64, note: &str| json!({"book": "Personal", "type": kind, "category": cat, "account": acc, "amount": amount, "note": note, "date": today().to_string()});
    m.add_money(&tx("income", "gaji", "bank", 5000, "")).unwrap();
    m.add_money(&tx("transfer", "tunai", "bank", 800, "")).unwrap();
    m.add_money(&tx("expense", "Makan", "tunai", 200, "")).unwrap();
    m.add_money(&tx("expense", "tagihan", "bank", 300, "internet")).unwrap();
    assert!(m.add_money(&tx("expense", "x", "bnak", 1, "")).is_err(), "rekening salah ketik");
    assert!(m.add_money(&tx("transfer", "bank", "bank", 1, "")).is_err());
    let s = m.totals("Personal").unwrap();
    assert_eq!(s["accounts"], json!([["bank", 4900], ["tunai", 600]]));
    assert_eq!((s["worth"].as_i64(), s["income"].as_u64(), s["expense"].as_u64()), (Some(5500), Some(5000), Some(500)));
    assert_eq!(s["sources"], json!([["gaji", 5000]]));
    assert_eq!(s["limits"], json!([["makan", 200, 500]]));
    assert_eq!(s["goals"][0]["saved"], 4900);
    assert_eq!(s["bills"][0]["paid"], true);
    assert_eq!(s["trend"].as_array().unwrap().len(), 6);
    m.report(&json!({"book": "Personal", "month": s["month"]})).unwrap();
    assert!(fs::read_to_string(root.join(format!("m2/Personal/Reports/{}.md", s["month"].as_str().unwrap()))).unwrap().contains("bank: 4900"));
    // cermin Markdown: edit di Obsidian terbaca, edit/hapus lewat program, database bisa dibangun ulang
    let month = today().strftime("%Y-%m").to_string();
    let file = root.join(format!("m2/Personal/Transactions/{month}.md"));
    let text = fs::read_to_string(&file).unwrap();
    fs::write(&file, text.replace("| 5000 |", "| 6000 |") + "\ncatatan saya\n").unwrap();
    assert_eq!(m.totals("Personal").unwrap()["income"], 6000);
    let row = m.totals("Personal").unwrap()["rows"].as_array().unwrap().iter().find(|r| r["type"] == "income").unwrap().clone();
    let mut changed = row.clone();
    changed["amount"] = 7000.into();
    changed["book"] = "Personal".into();
    m.act("money_edit", &changed).unwrap().unwrap();
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("| 7000 |") && text.ends_with("catatan saya\n"), "{text}");
    fs::remove_file(root.join("m2/money.db")).unwrap();
    assert_eq!(m.totals("Personal").unwrap()["income"], 7000, "dibangun ulang dari Markdown");
    let id = m.totals("Personal").unwrap()["rows"].as_array().unwrap().iter().find(|r| r["type"] == "income").unwrap()["id"].clone();
    m.act("money_delete", &json!({"id": id})).unwrap().unwrap();
    assert_eq!(m.totals("Personal").unwrap()["income"], 0);
    // baris rusak: dilaporkan, file tidak disentuh
    let broken = fs::read_to_string(&file).unwrap().replace("| 200 |", "| dua ratus |");
    fs::write(&file, &broken).unwrap();
    assert!(m.totals("Personal").unwrap()["unreadable"][0].as_str().unwrap().starts_with(&month));
    assert!(m.add_money(&tx("income", "x", "bank", 1, "")).is_err());
    assert_eq!(fs::read_to_string(&file).unwrap(), broken);
    // edit note dan tugas
    fs::write(root.join("n.md"), "a").unwrap();
    assert!(c.write_file(&json!({"path": "n.md", "content": "b", "expected": "basi"})).is_err());
    c.write_file(&json!({"path": "n.md", "content": "b", "expected": "a"})).unwrap();
    for bad in ["../x.md", "/etc/passwd", "a.txt", ".git/x.md", ""] {
        assert!(c.open_file(&json!({"path": bad})).is_err(), "{bad}");
    }
    let mut edit = c.tasks().unwrap()[0].clone();
    edit["text"] = "teks baru".into();
    c.act("task_edit", &edit).unwrap().unwrap();
    assert_eq!(c.tasks().unwrap()[0]["text"], "teks baru");
    let count = c.tasks().unwrap().len();
    c.act("task_delete", &c.tasks().unwrap()[0].clone()).unwrap().unwrap();
    assert_eq!(c.tasks().unwrap().len(), count - 1);
    // folder privat: tidak dipindai, dicari, atau dibuka
    fs::create_dir_all(root.join("99_Private")).unwrap();
    fs::write(root.join("99_Private/zzqx.md"), "kata-rahasia").unwrap();
    assert!(c.search("kata-rahasia").is_empty() && c.search("zzqx").is_empty());
    assert!(c.open_file(&json!({"path": "99_Private/zzqx.md"})).is_err());
    assert!(c.write_file(&json!({"path": "99_Private/zzqx.md", "content": "x", "expected": "kata-rahasia"})).is_err());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("99_Private/zzqx.md"), root.join("link.md")).unwrap();
        assert!(c.open_file(&json!({"path": "link.md"})).is_err(), "symlink ke privat");
    }
    // kunci akses dashboard
    let key = crate::web::access_key(&c).unwrap();
    assert_eq!((key.len(), crate::web::access_key(&c).unwrap()), (32, key.clone()));
    assert!(crate::web::authorized(&format!("a=1; sbk1={key}"), 1, &key));
    assert!(!crate::web::authorized(&format!("sbk2={key}"), 1, &key) && !crate::web::authorized("", 1, &key));
    // brankas: kunci folder privat, buka lagi, backup dan pulihkan
    let pass = "frasa-sandi-uji";
    fs::create_dir_all(root.join("99_Private/sub")).unwrap();
    fs::write(root.join("99_Private/sub/a.md"), "isi-rahasia").unwrap();
    assert_eq!(c.seal(pass).unwrap(), 2);
    assert!(!root.join("99_Private/sub/a.md").exists() && root.join("99_Private.age").exists());
    let sealed = fs::read(root.join("99_Private.age")).unwrap();
    assert!(sealed.starts_with(b"age-encryption.org/v1") && !sealed.windows(11).any(|w| w == b"isi-rahasia"));
    assert!(c.unseal("sandi-salah-sekali").is_err() && root.join("99_Private.age").exists());
    fs::write(root.join("99_Private/baru.md"), "x").unwrap();
    assert!(c.seal(pass).is_err(), "tidak boleh menimpa arsip");
    assert!(c.unseal(pass).is_err(), "folder tidak kosong");
    fs::remove_file(root.join("99_Private/baru.md")).unwrap();
    assert_eq!(c.unseal(pass).unwrap(), 2);
    assert_eq!(fs::read_to_string(root.join("99_Private/sub/a.md")).unwrap(), "isi-rahasia");
    assert!(c.backup(&root.join("di-dalam"), None).is_err());
    let out = std::env::temp_dir().join(format!("sbd-backup-{}", std::process::id()));
    let (plain, count, left_out) = c.backup(&out, None).unwrap();
    assert!(left_out && count > 3);
    let r = out.join("r1");
    crate::vault::restore_backup(&plain, &r, None).unwrap();
    assert!(r.join("80_System/history.db").exists() && !r.join("99_Private/sub/a.md").exists() && !r.join("80_System/.key").exists());
    let n: i64 = rusqlite::Connection::open(r.join("80_System/history.db")).unwrap().query_row("SELECT count(*) FROM version", [], |x| x.get(0)).unwrap();
    assert!(n > 0, "salinan database utuh");
    std::thread::sleep(std::time::Duration::from_millis(1100)); // nama backup per detik
    let (enc, _, left_out) = c.backup(&out, Some(pass)).unwrap();
    assert!(!left_out);
    crate::vault::restore_backup(&enc, &out.join("r2"), Some(pass)).unwrap();
    assert_eq!(fs::read_to_string(out.join("r2/99_Private/sub/a.md")).unwrap(), "isi-rahasia");
    assert!(crate::vault::restore_backup(&enc, &out.join("r2"), Some(pass)).is_err());
    fs::remove_dir_all(out).unwrap();
    // keamanan: huruf besar/kecil, "./", izin file kunci, tiket sekali pakai, peniru port, git
    assert!(c.is_private(Path::new("99_private/a.md")) && c.is_private(Path::new("./99_PRIVATE")));
    assert!(!c.is_private(Path::new("99_Private.md")));
    assert!(c.open_file(&json!({"path": "99_private/sub/a.md"})).is_err());
    let dotted = root.join("80_System/dot.toml");
    let base = "root='..'\nport=1\ntasks='T.md'\ninbox='in'\nbackups='bak'\nmoney='m'\nbooks=['Personal']\nexclude=[]\n";
    fs::create_dir_all(root.join("80_System")).unwrap();
    fs::write(&dotted, format!("private = [\"./99_Private\"]\n{base}")).unwrap();
    let d = load(&dotted).unwrap();
    assert_eq!(d.private, ["99_Private"]);
    assert!(d.search("isi-rahasia").is_empty());
    fs::write(&dotted, format!("private = [\".\"]\n{base}")).unwrap();
    assert!(load(&dotted).is_err());
    fs::write(&dotted, base).unwrap();
    let mut s = load(&dotted).unwrap();
    s.port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let server = crate::web::bind(&s).unwrap();
    let serving = load(&dotted).map(|mut x| { x.port = s.port; x }).unwrap();
    std::thread::spawn(move || crate::web::serve(&serving, server));
    let url = crate::web::login_url(&s).unwrap().expect("server sendiri dikenali");
    let key = crate::web::access_key(&s).unwrap();
    assert!(url.contains("/?once=") && !url.contains(&key));
    let get = |path: &str| {
        use std::io::{Read, Write};
        let mut t = std::net::TcpStream::connect(("127.0.0.1", s.port)).unwrap();
        write!(t, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", s.port).unwrap();
        let mut out = String::new();
        t.read_to_string(&mut out).unwrap();
        out
    };
    let path = &url[url.find("/?once=").unwrap()..];
    assert!(get(path).contains(&format!("sbk{}={key}", s.port)));
    assert!(!get(path).contains("Set-Cookie"), "tiket hanya sekali");
    assert!(!get("/?once=").contains("Set-Cookie"));
    assert!(!root.join("80_System/.ping").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(root.join("80_System/.key")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    // peniru di port: menjawab apa saja, tetapi tidak bisa membaca nonce
    let fake = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    s.port = fake.local_addr().unwrap().port();
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        if let Ok((mut t, _)) = fake.accept() {
            let _ = t.read(&mut [0u8; 512]);
            let _ = t.write_all(b"HTTP/1.1 200 OK\r\n\r\npalsu");
        }
    });
    assert!(crate::web::login_url(&s).unwrap().is_none());
    let repo = std::env::temp_dir().join(format!("sbd-git-{}", std::process::id()));
    fs::create_dir_all(&repo).unwrap();
    if std::process::Command::new("git").arg("-C").arg(&repo).args(["init", "-q"]).status().is_ok_and(|x| x.success()) {
        let git = |args: &[&str]| std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().is_ok_and(|x| x.success());
        assert!(crate::init::protect(&repo).is_none(), "tanpa config harus menolak");
        fs::create_dir_all(repo.join("80_System")).unwrap();
        fs::create_dir_all(repo.join("99_Private")).unwrap();
        fs::write(repo.join("99_Private/r.md"), "x").unwrap();
        fs::write(repo.join("80_System/.key"), "x").unwrap();
        fs::write(repo.join("80_System/dashboard.toml"), base).unwrap();
        let gc = crate::init::protect(&repo).unwrap();
        assert!(git(&["add", "-A"]) && crate::init::staged_safe(&repo, &gc));
        fs::write(repo.join(".gitignore"), "!99_Private/\n!99_Private/**\n").unwrap();
        assert!(!crate::init::staged_safe(&repo, &gc), "harus terdeteksi sebelum add");
        assert!(git(&["add", "-A"]));
        assert!(!crate::init::staged_safe(&repo, &gc), "negasi di .gitignore harus terdeteksi");
    }
    fs::remove_dir_all(repo).unwrap();
    // file tak terbaca (bukan UTF-8) tidak boleh ditimpa
    fs::write(root.join("T.md"), [0xff, 0xfe]).unwrap();
    assert!(c.add_task(&json!({"text": "x"})).is_err());
    assert_eq!(fs::read(root.join("T.md")).unwrap(), [0xff, 0xfe]);
    fs::remove_dir_all(root).unwrap();
}
