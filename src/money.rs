//! Ringkasan uang: saldo, tren, tagihan, target, laporan. Data dari `ledger`.
use crate::config::{Config, R};
use crate::text::{date, today};
use jiff::{civil::Date, ToSpan};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn sum(map: &mut BTreeMap<String, u64>, key: &str, n: u64) {
    let v = map.entry(key.to_string()).or_default();
    *v = v.saturating_add(n);
}

fn largest(map: BTreeMap<String, u64>) -> Vec<(String, u64)> {
    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v
}

impl Config {
    /// ringkasan bulan berjalan
    pub(crate) fn totals(&self, book: &str) -> R<Value> {
        self.summary(book, today())
    }

    fn summary(&self, book: &str, at: Date) -> R<Value> {
        let month = at.strftime("%Y-%m").to_string();
        let (rows, bad) = self.rows(book)?;
        let (mut income, mut expense) = (0u64, 0u64);
        let (mut spent, mut sources) = (BTreeMap::new(), BTreeMap::new());
        let mut balance: BTreeMap<String, i64> = self.account.iter().filter(|a| a.book == book)
            .map(|a| (a.name.clone(), a.opening)).collect();
        for r in &rows {
            // saldo: semua transaksi sampai bulan yang diminta
            if r.date[..7] <= *month.as_str() {
                let n = i64::try_from(r.amount).unwrap_or(i64::MAX);
                let mut add = |name: &str, x: i64| {
                    if let Some(v) = balance.get_mut(name) { *v = v.saturating_add(x); }
                };
                match r.kind.as_str() {
                    "income" => add(&r.account, n),
                    "expense" => add(&r.account, -n),
                    _ => { add(&r.account, -n); add(&r.category, n); }
                }
            }
            if r.date[..7] != month { continue; }
            match r.kind.as_str() {
                "income" => { income = income.saturating_add(r.amount); sum(&mut sources, &r.category.to_lowercase(), r.amount); }
                "expense" => { expense = expense.saturating_add(r.amount); sum(&mut spent, &r.category.to_lowercase(), r.amount); }
                _ => {}
            }
        }
        let trend: Vec<Value> = (0..6).rev().filter_map(|back: i32| at.checked_sub(back.months()).ok()).map(|m| {
            let m = m.strftime("%Y-%m").to_string();
            let of = |kind| rows.iter().filter(|r| r.date.starts_with(&m) && r.kind == kind).fold(0u64, |a, r| a.saturating_add(r.amount));
            json!([m, of("income"), of("expense")])
        }).collect();
        let limits: Vec<Value> = self.category_budget.get(book).into_iter().flatten()
            .map(|(cat, limit)| json!([cat, spent.get(&cat.to_lowercase()).copied().unwrap_or(0), limit])).collect();
        let bills: Vec<Value> = self.recurring.iter().filter(|b| b.book == book).map(|b| {
            // tanggal 31 di bulan pendek jatuh di hari terakhirnya
            let due = (1..=b.day.clamp(1, 31) as i8).rev().find_map(|d| Date::new(at.year(), at.month(), d).ok());
            let paid = rows.iter().any(|r| r.date.starts_with(&month) && r.kind == "expense" && r.note.eq_ignore_ascii_case(&b.name));
            json!({"name": b.name, "amount": b.amount, "due": due.map(|d| d.to_string()), "paid": paid,
                   "category": b.category, "account": b.account})
        }).collect();
        let goals: Vec<Value> = self.goal.iter().filter_map(|g| {
            balance.get(&g.account).map(|saved| json!({"name": g.name, "saved": saved, "target": g.target}))
        }).collect();
        let recent: Vec<Value> = rows.iter().rev().filter(|r| r.date[..7] == month).take(50)
            .map(|r| json!({"id": r.id, "date": r.date, "type": r.kind, "category": r.category, "note": r.note,
                            "amount": r.amount, "account": r.account})).collect();
        let worth = balance.values().fold(0i64, |a, v| a.saturating_add(*v));
        Ok(json!({"book": book, "month": month, "income": income, "expense": expense,
            "categories": largest(spent), "sources": largest(sources), "trend": trend, "limits": limits,
            "bills": bills, "goals": goals, "accounts": balance.into_iter().collect::<Vec<_>>(), "worth": worth,
            "budget": self.budget.get(book).copied().unwrap_or(0), "unreadable": bad, "rows": recent}))
    }

    /// {"book": ..., "month": "YYYY-MM"} -> Reports/YYYY-MM.md (versi lama tersimpan di riwayat)
    pub(crate) fn report(&self, d: &Value) -> R<()> {
        let book = d["book"].as_str().filter(|b| self.books.iter().any(|x| x == b)).ok_or("invalid book or type")?;
        let at = date(&format!("{}-01", d["month"].as_str().unwrap_or(""))).ok_or("invalid date")?;
        let s = self.summary(book, at)?;
        let t = |en: &'static str, id: &'static str| if self.lang == "id" { id } else { en };
        let month = at.strftime("%Y-%m");
        let mut out = format!("---\ntype: report\nsource: human\n---\n# {} {book} {month}\n\n- {}: {}\n- {}: {}\n- {}: {}\n",
            t("Money report", "Laporan uang"), t("Income", "Pemasukan"), s["income"], t("Expenses", "Pengeluaran"), s["expense"],
            t("Difference", "Selisih"), s["income"].as_i64().unwrap_or(0) - s["expense"].as_i64().unwrap_or(0));
        for (title, key) in [(t("Income by source", "Sumber pemasukan"), "sources"),
            (t("Spending by category", "Pengeluaran per kategori"), "categories"), (t("Account balances", "Saldo rekening"), "accounts")] {
            out += &format!("\n## {title}\n");
            for row in s[key].as_array().into_iter().flatten() {
                out += &format!("- {}: {}\n", row[0].as_str().unwrap_or(""), row[1]);
            }
        }
        self.save(&self.root.join(&self.money).join(book).join("Reports").join(format!("{month}.md")), out)
    }
}
