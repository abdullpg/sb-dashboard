//! Dashboard lokal Second Brain.
//! Pakai: sb-dashboard [x.toml] [serve | tray | link | state | search <teks> | history | backup|restore-backup|lock|unlock | task|toggle|capture|money|inbox|daily|update|restore|report|money_edit|money_delete|task_edit|task_delete|write <json>]
//! Aman untuk file: hanya menambah baris / centang tugas, tulis atomik,
//! versi lama disalin ke folder backup, hanya mendengar di 127.0.0.1.
mod config;
mod daily;
mod edit;
mod ledger;
mod history;
mod inbox;
mod init;
mod money;
mod notes;
mod state;
mod store;
mod tasks;
mod template;
mod text;
mod tray;
mod vault;
mod web;
#[cfg(test)]
mod tests;

use config::load;
use serde_json::Value;
use std::path::PathBuf;
use web::{bind, serve};

pub(crate) fn die(m: impl std::fmt::Display) -> ! {
    eprintln!("{m}");
    std::process::exit(1)
}

fn main() {
    let mut args = std::env::args().skip(1).peekable();
    // default: dashboard.toml di 80_System, satu tingkat di atas binary
    let path = args.next_if(|a| a.ends_with(".toml")).map(PathBuf::from).unwrap_or_else(|| {
        std::env::current_exe().ok()
            .and_then(|p| Some(p.parent()?.parent()?.join("dashboard.toml")))
            .unwrap_or_else(|| "dashboard.toml".into())
    });
    let cmd = args.next().unwrap_or_else(|| "serve".into());
    if cmd == "init" {
        return init::run(args.collect()).unwrap_or_else(|m| die(m));
    }
    let c = load(&path).unwrap_or_else(|m| {
        die(format!("config {}: {m}\nFirst time? Run: sb-dashboard init", path.display()))
    });
    if ["backup", "restore-backup", "lock", "unlock"].contains(&cmd.as_str()) {
        return vault::command(&c, &cmd, &args.collect::<Vec<_>>()).unwrap_or_else(|m| die(m));
    }
    let arg = args.next().unwrap_or_default();
    match cmd.as_str() {
        "serve" => serve(&c, bind(&c).unwrap_or_else(|m| die(m))),
        "link" => println!("{}", web::link(&c).unwrap_or_else(|m| die(m))),
        "tray" => tray::run(&c),
        "state" => println!("{}", c.state().unwrap_or_else(|m| die(m))),
        "update" if arg.is_empty() => {
            for u in c.updates().unwrap_or_else(|m| die(m)) {
                println!("{}\t{}", u["state"].as_str().unwrap_or(""), u["file"].as_str().unwrap_or(""));
            }
        }
        "history" => {
            for v in c.versions(50).unwrap_or_else(|m| die(m)) {
                println!("{}\t{}\t{}\t{}", v["id"], v["time"].as_str().unwrap_or(""), v["action"].as_str().unwrap_or(""), v["path"].as_str().unwrap_or(""));
            }
        }
        "search" if !arg.trim().is_empty() => c.search(arg.trim()).iter().for_each(|l| println!("{l}")),
        name => {
            let d = serde_json::from_str::<Value>(&arg).unwrap_or_else(|_| die("argument must be JSON"));
            match c.act(name, &d) {
                Some(Ok(())) => println!("ok"),
                Some(Err(m)) => die(m),
                None => die("commands: init <folder> [--lang en|id] [--tools list] [--autostart] | update | serve | tray | link | state | search <text> | task|toggle|capture|money|inbox|daily <json>"),
            }
        }
    }
}
