//! Buku besar di SQLite (WAL) dengan cermin Markdown per bulan, dua arah:
//! tulisan lewat program memperbarui database lalu tabel; edit tabel di Obsidian
//! diimpor kembali. Database bisa dihapus kapan saja dan dibangun ulang dari Markdown.
use crate::{config::{e, Config, R}, store::{owner_only, read}, text::{clean, date, day}};
use rusqlite::{params, Connection, TransactionBehavior};
use serde_json::Value;
use std::{fs, path::PathBuf, time::Duration};

pub(crate) const HEADER_EN: &str = "| Date | Type | Category | Description | Amount | Account |\n|---|---|---|---|---|---|\n";
pub(crate) const HEADER_ID: &str = "| Tanggal | Tipe | Kategori | Deskripsi | Jumlah (IDR) | Akun |\n|---|---|---|---|---|---|\n";

/// kategori = sumber (income) atau rekening tujuan (transfer)
pub(crate) struct Row { pub id: i64, pub date: String, pub kind: String, pub category: String, pub note: String, pub amount: u64, pub account: String }

/// teks sebelum tabel, baris transaksi, teks sesudah tabel. Err = nomor baris yang tidak terbaca.
fn parse(text: &str, month: &str) -> Result<(String, Vec<Row>, String), usize> {
    let (mut before, mut rows, mut after) = (String::new(), Vec::new(), String::new());
    let (mut table, mut done) = (false, false);
    for (i, line) in text.lines().enumerate() {
        let t = line.trim();
        if !done && t.starts_with('|') {
            let c: Vec<&str> = t.trim_matches('|').split('|').map(str::trim).collect();
            if !table { table = true; continue; } // judul kolom
            if c.iter().all(|x| x.chars().all(|ch| "-: ".contains(ch))) { continue; }
            let valid = (5..=6).contains(&c.len())
                && c[0].starts_with(month) && date(c[0]).is_some()
                && ["income", "expense", "transfer"].contains(&c[1]);
            let (true, Ok(amount)) = (valid, c.get(4).unwrap_or(&"").parse::<i64>()) else { return Err(i + 1) };
            if amount < 0 { return Err(i + 1); }
            rows.push(Row { id: 0, date: c[0].into(), kind: c[1].into(), category: c[2].into(), note: c[3].into(),
                amount: amount as u64, account: c.get(5).unwrap_or(&"").to_string() });
        } else {
            done = table;
            let part = if table { &mut after } else { &mut before };
            part.push_str(line);
            part.push('\n');
        }
    }
    Ok((before, rows, after))
}

impl Config {
    pub(crate) fn money_file(&self, book: &str, month: &str) -> PathBuf {
        self.root.join(&self.money).join(book).join("Transactions").join(format!("{month}.md"))
    }

    fn ledger_db(&self) -> R<Connection> {
        let path = self.root.join(&self.ledger);
        fs::create_dir_all(path.parent().ok_or("path")?).map_err(e)?;
        let db = Connection::open(&path).map_err(e)?;
        owner_only(&path, 0o600);
        db.busy_timeout(Duration::from_secs(5)).map_err(e)?;
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS txn(id INTEGER PRIMARY KEY AUTOINCREMENT, book TEXT NOT NULL, date TEXT NOT NULL,
              kind TEXT NOT NULL, category TEXT NOT NULL, note TEXT NOT NULL, amount INTEGER NOT NULL, account TEXT NOT NULL);
            CREATE INDEX IF NOT EXISTS txn_book_date ON txn(book, date);
            CREATE TABLE IF NOT EXISTS mirror(book TEXT NOT NULL, month TEXT NOT NULL, content TEXT NOT NULL,
              PRIMARY KEY(book, month));").map_err(e)?;
        Ok(db)
    }

    /// impor file yang berubah sejak terakhir ditulis. Kembalikan file yang tidak terbaca.
    /// Pemanggil harus memegang `lock()`.
    fn sync(&self, db: &mut Connection, book: &str) -> R<Vec<String>> {
        let mut bad = Vec::new();
        let dir = self.root.join(&self.money).join(book).join("Transactions");
        if !dir.exists() { return Ok(bad); }
        for entry in fs::read_dir(dir).map_err(e)? {
            let path = entry.map_err(e)?.path();
            let month = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            if path.extension().is_none_or(|x| x != "md") || date(&format!("{month}-01")).is_none() {
                continue;
            }
            let content = read(&path)?;
            let seen: Option<String> = db.query_row("SELECT content FROM mirror WHERE book=?1 AND month=?2",
                [book, &month], |r| r.get(0)).ok();
            if seen.as_deref() == Some(content.as_str()) { continue; }
            match parse(&content, &month) {
                Err(line) => bad.push(format!("{month}.md:{line}")),
                Ok((_, rows, _)) => {
                    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(e)?;
                    tx.execute("DELETE FROM txn WHERE book=?1 AND substr(date,1,7)=?2", [book, &month]).map_err(e)?;
                    for r in rows { insert(&tx, book, &r)?; }
                    remember(&tx, book, &month, &content)?;
                    tx.commit().map_err(e)?;
                }
            }
        }
        Ok(bad)
    }

    /// semua transaksi satu buku, plus baris Markdown yang perlu diperbaiki
    pub(crate) fn rows(&self, book: &str) -> R<(Vec<Row>, Vec<String>)> {
        let mut db = self.ledger_db()?;
        let bad = self.sync(&mut db, book)?;
        let mut q = db.prepare("SELECT id, date, kind, category, note, amount, account FROM txn WHERE book=?1 ORDER BY date, id").map_err(e)?;
        let rows = q.query_map([book], |r| Ok(Row { id: r.get(0)?, date: r.get(1)?, kind: r.get(2)?, category: r.get(3)?,
            note: r.get(4)?, amount: r.get::<_, i64>(5)? as u64, account: r.get(6)? })).map_err(e)?;
        Ok((rows.collect::<Result<_, _>>().map_err(e)?, bad))
    }

    /// ubah database dan cermin satu bulan sebagai satu kesatuan
    fn change(&self, book: &str, months: &[String], edit: impl FnOnce(&Connection) -> R<()>) -> R<()> {
        let mut db = self.ledger_db()?;
        let bad = self.sync(&mut db, book)?;
        if let Some(b) = bad.iter().find(|b| months.iter().any(|m| b.starts_with(m.as_str()))) {
            return Err(format!("fix this line in Markdown first: {b}"));
        }
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(e)?;
        edit(&tx)?;
        for month in months {
            let path = self.money_file(book, month);
            let old = read(&path)?;
            let (mut before, _, after) = parse(&old, month).map_err(|_| "unreadable ledger file")?;
            if before.is_empty() {
                let title = if self.lang == "id" { "Transaksi" } else { "Transactions" };
                before = format!("# {title} {book} {month}\n\n");
            }
            let mut out = before + if self.lang == "id" { HEADER_ID } else { HEADER_EN };
            let mut q = tx.prepare("SELECT date, kind, category, note, amount, account FROM txn
                WHERE book=?1 AND substr(date,1,7)=?2 ORDER BY date, id").map_err(e)?;
            let lines = q.query_map([book, month], |r| Ok(format!("| {} | {} | {} | {} | {} | {} |\n", r.get::<_, String>(0)?,
                r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, i64>(4)?, r.get::<_, String>(5)?))).map_err(e)?;
            for line in lines { out += &line.map_err(e)?; }
            out += &after;
            self.save(&path, &out)?;
            remember(&tx, book, month, &out)?;
        }
        tx.commit().map_err(e)
    }

    /// validasi satu transaksi dari web/CLI
    fn input(&self, book: &str, d: &Value) -> R<Row> {
        let kind = d["type"].as_str().unwrap_or("");
        if !self.books.iter().any(|b| b == book) || !["income", "expense", "transfer"].contains(&kind) {
            return Err("invalid book or type".into());
        }
        let amount = d["amount"].as_u64().or_else(|| d["amount"].as_str()?.parse().ok())
            .filter(|n| *n <= i64::MAX as u64).ok_or("invalid amount")?;
        if amount == 0 { return Err("amount must be greater than 0".into()); }
        let (category, account) = (clean(&d["category"], 40), clean(&d["account"], 40));
        if kind == "transfer" && (account.is_empty() || category.is_empty() || account == category) {
            return Err("a transfer needs two different accounts".into());
        }
        // bila rekening didaftarkan, salah ketik ditolak supaya saldo tidak meleset diam-diam
        let known: Vec<&str> = self.account.iter().filter(|a| a.book == book).map(|a| a.name.as_str()).collect();
        if !known.is_empty() {
            let unknown = |n: &str| !known.contains(&n);
            if unknown(&account) || (kind == "transfer" && unknown(&category)) {
                return Err("unknown account".into());
            }
        }
        Ok(Row { id: 0, date: day(&d["date"])?.to_string(), kind: kind.into(), category, note: clean(&d["note"], 120), amount, account })
    }

    pub(crate) fn add_money(&self, d: &Value) -> R<()> {
        let book = d["book"].as_str().unwrap_or("");
        let row = self.input(book, d)?;
        self.change(book, &[row.date[..7].to_string()], |db| insert(db, book, &row))
    }

    /// buku dan bulan sebuah transaksi
    fn locate(&self, d: &Value) -> R<(i64, String, String)> {
        let id = d["id"].as_i64().or_else(|| d["id"].as_str()?.parse().ok()).ok_or("invalid line")?;
        let mut db = self.ledger_db()?;
        for book in &self.books { self.sync(&mut db, book)?; }
        db.query_row("SELECT book, substr(date,1,7) FROM txn WHERE id=?1", [id], |r| Ok((id, r.get(0)?, r.get(1)?)))
            .map_err(|_| "file changed, reload the page".into())
    }

    pub(crate) fn edit_money(&self, d: &Value) -> R<()> {
        let (id, book, month) = self.locate(d)?;
        let row = self.input(&book, d)?;
        let mut months = vec![month];
        if row.date[..7] != months[0] { months.push(row.date[..7].to_string()); }
        self.change(&book, &months, |db| db.execute(
            "UPDATE txn SET date=?1, kind=?2, category=?3, note=?4, amount=?5, account=?6 WHERE id=?7",
            params![row.date, row.kind, row.category, row.note, row.amount as i64, row.account, id]).map(drop).map_err(e))
    }

    pub(crate) fn delete_money(&self, d: &Value) -> R<()> {
        let (id, book, month) = self.locate(d)?;
        self.change(&book, &[month], |db| db.execute("DELETE FROM txn WHERE id=?1", [id]).map(drop).map_err(e))
    }
}

fn insert(db: &Connection, book: &str, r: &Row) -> R<()> {
    db.execute("INSERT INTO txn(book, date, kind, category, note, amount, account) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![book, r.date, r.kind, r.category, r.note, r.amount as i64, r.account]).map(drop).map_err(e)
}

fn remember(db: &Connection, book: &str, month: &str, content: &str) -> R<()> {
    db.execute("INSERT INTO mirror(book, month, content) VALUES (?1,?2,?3)
        ON CONFLICT(book, month) DO UPDATE SET content=?3", [book, month, content]).map(drop).map_err(e)
}
