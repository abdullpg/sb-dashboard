//! Config dari dashboard.toml dan validasinya.
use std::{collections::BTreeMap, fs, path::{Component, Path, PathBuf}};
use serde::Deserialize;

pub(crate) type R<T> = Result<T, String>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    /// file config ini, untuk dimuat ulang
    #[serde(skip)]
    pub(crate) file: PathBuf,
    /// relatif terhadap folder file config
    pub(crate) root: PathBuf,
    pub(crate) port: u16,
    pub(crate) tasks: String,
    pub(crate) inbox: String,
    pub(crate) backups: String,
    pub(crate) money: String,
    pub(crate) books: Vec<String>,
    pub(crate) exclude: Vec<String>,
    #[serde(default)]
    pub(crate) source: Vec<Source>,
    /// tujuan proses Inbox
    #[serde(default = "move_to")]
    pub(crate) move_to: BTreeMap<String, String>,
    #[serde(default = "daily_dir")]
    pub(crate) daily: String,
    #[serde(default = "daily_template")]
    pub(crate) daily_template: String,
    /// anggaran pengeluaran bulanan per buku
    #[serde(default)]
    pub(crate) budget: BTreeMap<String, u64>,
    #[serde(default)]
    pub(crate) category_budget: BTreeMap<String, BTreeMap<String, u64>>,
    /// rekening / dompet / e-wallet dengan saldo awal
    #[serde(default)]
    pub(crate) account: Vec<Account>,
    #[serde(default)]
    pub(crate) goal: Vec<Goal>,
    #[serde(default)]
    pub(crate) recurring: Vec<Recurring>,
    #[serde(default = "history")]
    pub(crate) history: String,
    /// folder pemilik: tidak dipindai, dicari, ditampilkan, atau diedit program
    #[serde(default = "private")]
    pub(crate) private: Vec<String>,
    #[serde(default = "ledger")]
    pub(crate) ledger: String,
    /// "en" (default) atau "id"
    #[serde(default = "lang")]
    pub(crate) lang: String,
    /// kode ISO 4217, hanya untuk tampilan; jumlah selalu bilangan bulat
    #[serde(default = "currency")]
    pub(crate) currency: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Account {
    pub(crate) name: String,
    #[serde(default = "personal")]
    pub(crate) book: String,
    #[serde(default)]
    pub(crate) opening: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Goal {
    pub(crate) name: String,
    pub(crate) target: u64,
    pub(crate) account: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Recurring {
    pub(crate) name: String,
    pub(crate) amount: u64,
    pub(crate) day: u32,
    #[serde(default)]
    pub(crate) category: String,
    #[serde(default)]
    pub(crate) account: String,
    #[serde(default = "personal")]
    pub(crate) book: String,
}

pub(crate) fn personal() -> String { "Personal".into() }
pub(crate) fn history() -> String { "80_System/history.db".into() }

pub(crate) fn ledger() -> String { "60_Money/money.db".into() }

pub(crate) fn private() -> Vec<String> { vec!["99_Private".into()] }

pub(crate) fn lang() -> String { "en".into() }
pub(crate) fn currency() -> String { "IDR".into() }

pub(crate) fn move_to() -> BTreeMap<String, String> {
    [("archive", "90_Archive/Inbox"), ("knowledge", "30_Knowledge/Notes"),
     ("research", "40_Research/Active"), ("writing", "50_Writing/Ideas")]
        .map(|(k, v)| (k.to_string(), v.to_string())).into()
}

pub(crate) fn daily_dir() -> String { "10_Self/Journal/Daily".into() }

pub(crate) fn daily_template() -> String { "80_System/Templates/Daily.md".into() }

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Source {
    pub(crate) title: String,
    pub(crate) folder: String,
    #[serde(rename = "type")]
    pub(crate) kind: Option<String>,
    #[serde(default)]
    pub(crate) hide_status: Vec<String>,
    #[serde(default = "eight")]
    pub(crate) limit: usize,
}

pub(crate) fn eight() -> usize { 8 }

pub(crate) fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }

/// config baru harus lolos validasi yang sama dengan saat dimuat
pub(crate) fn check(path: &Path, text: &str) -> R<()> {
    let probe = path.with_extension("toml.check");
    fs::write(&probe, text).map_err(e)?;
    let result = load(&probe).map(drop);
    let _ = fs::remove_file(probe);
    result
}

/// apakah path relatif `rel` berada di dalam `folder`; tanpa peka huruf besar karena
/// disk macOS dan Windows umumnya begitu, jadi "99_private" membuka "99_Private"
fn under(rel: &Path, folder: &str) -> bool {
    let fold = |p: &Path| p.components().filter(|x| matches!(x, Component::Normal(_)))
        .map(|x| x.as_os_str().to_string_lossy().to_lowercase()).collect::<Vec<_>>();
    let (rel, folder) = (fold(rel), fold(Path::new(folder)));
    !folder.is_empty() && rel.starts_with(&folder)
}

impl Config {
    pub(crate) fn is_private(&self, rel: &Path) -> bool {
        self.private.iter().any(|p| under(rel, p))
    }
}

pub(crate) fn load(path: &Path) -> R<Config> {
    let mut c: Config = toml::from_str(&fs::read_to_string(path).map_err(e)?).map_err(e)?;
    c.root = path.parent().unwrap_or(Path::new("")).join(&c.root).canonicalize().map_err(e)?;
    // Windows: canonicalize memberi prefiks \\?\ yang tidak dipahami Explorer
    if let Some(plain) = c.root.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        c.root = plain.into();
    }
    let mut all = vec![&c.tasks, &c.inbox, &c.backups, &c.money, &c.daily, &c.daily_template, &c.history, &c.ledger];
    all.extend(c.move_to.values());
    all.extend(c.books.iter().chain(c.source.iter().map(|s| &s.folder)));
    for p in all.iter().copied().chain(&c.private) {
        if !Path::new(p).components().all(|x| matches!(x, Component::Normal(_) | Component::CurDir)) {
            return Err(format!("config path must stay inside root: {p}"));
        }
    }
    // "./99_Private" sama dengan "99_Private": buang komponen "." sebelum dibandingkan
    let normal = |list: &[String]| list.iter()
        .map(|p| Path::new(p).components().filter(|x| matches!(x, Component::Normal(_))).collect::<PathBuf>().display().to_string())
        .collect::<Vec<_>>();
    let (private, exclude) = (normal(&c.private), normal(&c.exclude));
    if private.iter().any(String::is_empty) {
        return Err("private folder cannot be the vault itself".into());
    }
    if let Some(p) = all.iter().find(|p| private.iter().any(|x| under(Path::new(p), x))) {
        return Err(format!("config path points into a private folder: {p}"));
    }
    (c.private, c.exclude) = (private, exclude);
    for p in [&mut c.history, &mut c.ledger] {
        *p = Path::new(p).components().filter_map(|x| match x { Component::Normal(n) => n.to_str(), _ => None }).collect::<Vec<_>>().join("/");
    }
    c.file = path.to_path_buf();
    Ok(c)
}
