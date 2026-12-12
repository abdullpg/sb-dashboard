//! Server HTTP lokal.
use crate::{config::{load, Config, R}, die};
use serde_json::{json, Value};
use crate::{config::e, store::owner_only};
use std::{fs, io::Read};
use tiny_http::{Header, Method, Request, Response, Server};

pub(crate) const FONTS: &[(&str, &[u8])] = &[
    ("/font/literata.woff2", include_bytes!("../ui/fonts/literata-wght.woff2")),
    ("/font/plex-400.woff2", include_bytes!("../ui/fonts/ibm-plex-sans-400.woff2")),
    ("/font/plex-600.woff2", include_bytes!("../ui/fonts/ibm-plex-sans-600.woff2")),
];
/// tanpa sumber luar, tidak bisa dibingkai situs lain (anti-clickjacking)
const SECURITY: [(&str, &str); 4] = [
    ("Content-Security-Policy", "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'; object-src 'none'"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
    ("Referrer-Policy", "no-referrer"),
];
const PAGE: &str = include_str!("../ui/ui.html");

pub(crate) const STYLE: &str = include_str!("../ui/style.css");

pub(crate) const MANIFEST: &str = r##"{"name":"Second Brain","short_name":"Brain","start_url":"/","display":"standalone","background_color":"#eef1f4","theme_color":"#17233b","icons":[{"src":"/icon.svg","sizes":"any","type":"image/svg+xml"}]}"##;

pub(crate) const ICON: &str = include_str!("../ui/icon.svg");

const SCRIPT: &str = concat!(
    include_str!("../ui/js/i18n.js"),
    include_str!("../ui/js/util.js"),
    include_str!("../ui/js/money.js"),
    include_str!("../ui/js/render.js"),
    include_str!("../ui/js/editor.js"),
    include_str!("../ui/js/actions.js"),
);

pub(crate) fn header<'a>(req: &'a Request, name: &'static str) -> &'a str {
    req.headers().iter().find(|h| h.field.equiv(name)).map_or("", |h| h.value.as_str())
}

pub(crate) fn handle(c: &Config, req: &mut Request) -> (u16, String, &'static str) {
    let err = |code, m: &str| (code, json!({ "error": m }).to_string(), "application/json");
    // tolak DNS rebinding
    let host = header(req, "Host");
    if host != format!("127.0.0.1:{}", c.port) && host != format!("localhost:{}", c.port) {
        return err(403, "rejected");
    }
    let url = req.url().to_string();
    if url.starts_with("/api/") {
        let Ok(key) = access_key(c) else { return err(500, "cannot read the access key") };
        if !authorized(header(req, "Cookie"), c.port, &key) {
            return err(401, "open the link shown by: sb-dashboard link");
        }
    }
    match (req.method(), url.as_str()) {
        (Method::Get, "/") => (200, PAGE.into(), "text/html"),
        (Method::Get, "/manifest.json") => (200, MANIFEST.into(), "application/manifest+json"),
        (Method::Get, "/icon.svg") => (200, ICON.into(), "image/svg+xml"),
        (Method::Get, "/style.css") => (200, STYLE.into(), "text/css"),
        (Method::Get, "/app.js") => (200, SCRIPT.into(), "text/javascript"),
        (Method::Get, "/api/updates") => match c.updates() {
            Ok(v) => (200, json!(v).to_string(), "application/json"),
            Err(m) => err(500, &m),
        },
        (Method::Get, "/api/history") => match c.versions(30) {
            Ok(v) => (200, json!(v).to_string(), "application/json"),
            Err(m) => err(500, &m),
        },
        (Method::Get, "/api/state") => match c.state() {
            Ok(v) => (200, v.to_string(), "application/json"),
            Err(m) => err(500, &m),
        },
        (Method::Post, _) => {
            // JSON wajib: situs lain tak bisa mengirimnya tanpa preflight CORS (anti-CSRF)
            if header(req, "Content-Type") != "application/json" { return err(403, "rejected"); }
            let mut body = String::new();
            if req.as_reader().take(2_000_000).read_to_string(&mut body).is_err() { return err(400, "invalid data"); }
            let Ok(d) = serde_json::from_str::<Value>(&body) else { return err(400, "invalid data") };
            let name = url.strip_prefix("/api/").unwrap_or("");
            if name == "search" {
                let q = d["q"].as_str().unwrap_or("").trim();
                let results = if q.is_empty() { Vec::new() } else { c.search(q) };
                return (200, json!({ "results": results }).to_string(), "application/json");
            }
            if name == "open" {
                return match c.open_file(&d) {
                    Ok(v) => (200, v.to_string(), "application/json"),
                    Err(m) => err(400, &m),
                };
            }
            let Some(done) = c.act(name, &d) else { return err(404, "not found") };
            match done {
                Ok(()) => (200, "{\"ok\":true}".into(), "application/json"),
                Err(m) => err(400, &m),
            }
        }
        _ => err(404, "not found"),
    }
}

pub(crate) fn bind(c: &Config) -> R<Server> {
    Server::http(("127.0.0.1", c.port)).map_err(|m| format!("port {}: {m}", c.port))
}

pub(crate) fn serve(c: &Config, server: Server) {
    println!("Dashboard: {}  (Ctrl+C to stop)\nVault: {}", link(c).unwrap_or_else(|m| die(m)), c.root.display());
    // ponytail: satu request per waktu; cukup untuk satu pengguna
    for mut req in server.incoming_requests() {
        // muat ulang config tiap permintaan agar editan langsung berlaku (port butuh restart);
        // config yang sedang rusak (diedit di luar) tidak mematikan server: pakai yang lama
        let fresh = load(&c.file).ok().map(|mut x| { x.port = c.port; x });
        if let Some((_, data)) = FONTS.iter().find(|(p, _)| req.method() == &Method::Get && req.url() == *p) {
            let _ = req.respond(secure(Response::from_data(*data), "font/woff2", "max-age=31536000, immutable"));
            continue;
        }
        let current = fresh.as_ref().unwrap_or(c);
        // link berisi kunci: simpan sebagai cookie lalu bersihkan alamatnya
        if let Some(given) = req.url().strip_prefix("/?key=") {
            if access_key(current).is_ok_and(|k| k == given) {
                let cookie = format!("sbk{}={given}; HttpOnly; SameSite=Strict; Path=/; Max-Age=31536000", current.port);
                let redirect = Response::from_string("").with_status_code(303)
                    .with_header(Header::from_bytes("Set-Cookie", cookie).expect("header"))
                    .with_header(Header::from_bytes("Location", "/").expect("header"));
                let _ = req.respond(secure(redirect, "text/plain", "no-store"));
                continue;
            }
        }
        let (code, body, kind) = handle(current, &mut req);
        let kind = format!("{kind}; charset=utf-8");
        let _ = req.respond(secure(Response::from_string(body).with_status_code(code), &kind, "no-store"));
    }
}

fn secure<R: Read>(response: Response<R>, kind: &str, cache: &str) -> Response<R> {
    SECURITY.iter().chain(&[("Content-Type", kind), ("Cache-Control", cache)]).fold(response, |r, (name, value)| {
        r.with_header(Header::from_bytes(*name, *value).expect("static header"))
    })
}

/// kunci akses acak; hanya pemilik yang bisa membaca filenya
pub(crate) fn access_key(c: &Config) -> R<String> {
    let path = c.root.join("80_System/.key");
    if let Ok(k) = fs::read_to_string(&path) {
        if k.trim().len() == 32 { return Ok(k.trim().to_string()); }
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(e)?;
    let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    fs::create_dir_all(path.parent().ok_or("path")?).map_err(e)?;
    fs::write(&path, &key).map_err(e)?;
    owner_only(&path, 0o600);
    Ok(key)
}

pub(crate) fn link(c: &Config) -> R<String> {
    Ok(format!("http://127.0.0.1:{}/?key={}", c.port, access_key(c)?))
}

/// cookie dipisah per port karena browser tidak membedakan port
pub(crate) fn authorized(cookies: &str, port: u16, key: &str) -> bool {
    let want = format!("sbk{port}={key}");
    cookies.split(';').any(|c| c.trim() == want)
}
