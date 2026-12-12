//! Ikon system tray. Server jalan di proses yang sama.
//! Linux memakai StatusNotifierItem (ksni); Windows dan macOS memakai tray-icon.
#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg_attr(not(target_os = "linux"), path = "desktop.rs")]
mod backend;

use crate::{config::{load, Config}, web::{bind, login_url, serve}};
use std::{path::Path, process::Command};

#[derive(Clone, Copy)]
pub(crate) enum Action { Open, Capture, Today, Folder, Quit }

/// label menu; None = garis pemisah
fn menu(lang: &str) -> [Option<(Action, &'static str)>; 6] {
    let t = |en, id| if lang == "id" { id } else { en };
    [
        Some((Action::Open, t("Open dashboard", "Buka dashboard"))),
        Some((Action::Capture, t("Capture to Inbox", "Tangkap ke Inbox"))),
        Some((Action::Today, t("Today", "Hari ini"))),
        Some((Action::Folder, t("Open vault folder", "Buka folder vault"))),
        None,
        Some((Action::Quit, t("Quit", "Keluar"))),
    ]
}

#[derive(Clone)]
struct App { file: std::path::PathBuf, port: u16, root: std::path::PathBuf, lock: std::path::PathBuf }

impl App {
    fn open(&self, fragment: &str) {
        let url = load(&self.file).and_then(|mut c| { c.port = self.port; login_url(&c) });
        match url {
            Ok(Some(url)) => open_app(&format!("{url}{fragment}")),
            Ok(None) => eprintln!("port {} is not answered by this vault's dashboard; not opening it", self.port),
            Err(m) => eprintln!("{m}"),
        }
    }

    fn run(&self, a: Action) {
        match a {
            Action::Open => self.open(""),
            Action::Capture => self.open("#capture"),
            Action::Today => self.open("#today"),
            Action::Folder => open_folder(&self.root),
            Action::Quit => {
                // tunggu tulisan yang sedang berjalan sebelum keluar
                let f = std::fs::File::open(&self.lock);
                if let Ok(f) = &f { let _ = f.lock(); }
                std::process::exit(0)
            }
        }
    }
}

fn spawn(program: &str, args: &[&str]) -> bool {
    match Command::new(program).args(args).spawn() {
        Ok(mut c) => { std::thread::spawn(move || c.wait()); true }
        Err(_) => false,
    }
}

/// jendela aplikasi tanpa tab bila memungkinkan, selain itu browser default
fn open_app(url: &str) {
    let app = format!("--app={url}");
    if cfg!(windows) {
        spawn("cmd", &["/C", "start", "", "msedge", &app]);
    } else if cfg!(target_os = "macos") {
        let chrome = Command::new("open").args(["-na", "Google Chrome", "--args", &app]).status();
        if !chrome.is_ok_and(|s| s.success()) { spawn("open", &[url]); }
    } else if !["google-chrome", "chromium", "chromium-browser"].iter().any(|b| spawn(b, &[&app])) {
        spawn("xdg-open", &[url]);
    }
}

fn open_folder(dir: &Path) {
    let program = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    spawn(program, &[&dir.to_string_lossy()]);
}

/// ikon 32x32 RGBA: kotak navy dengan tiga garis kuning, sama dengan icon.svg
fn icon_rgba() -> Vec<u8> {
    let mut data = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32 {
        for x in 0..32 {
            let line = [(9, 25), (15, 25), (21, 18)].iter().any(|&(top, end)| (top..top + 3).contains(&y) && (7..end).contains(&x));
            data.extend_from_slice(if line { &[255, 216, 77, 255] } else { &[23, 35, 59, 255] });
        }
    }
    data
}

pub(crate) fn run(c: &Config) {
    let app = App {
        file: c.file.clone(),
        port: c.port,
        root: c.root.clone(),
        lock: c.root.join(&c.backups).join(".lock"),
    };
    // port terpakai = server sudah jalan: cukup tampilkan ikon
    let server = bind(c).map_err(|m| eprintln!("{m}; using the server that is already running")).ok();
    let lang = c.lang.clone();
    // Windows: lepas jendela console supaya hanya ikon tray yang tinggal
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" { fn FreeConsole() -> i32; }
        unsafe { FreeConsole() };
    }
    // macOS mewajibkan ikon di thread utama, jadi server pindah ke thread lain
    std::thread::scope(|s| {
        if let Some(server) = server { s.spawn(move || serve(c, server)); }
        backend::run(app, &lang)
    })
}
