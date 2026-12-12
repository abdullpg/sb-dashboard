//! Pembersihan masukan.
use crate::config::R;
use jiff::{civil::Date, Zoned};
use serde_json::Value;

pub(crate) fn clean(v: &Value, limit: usize) -> String {
    let s = v.as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
    s.chars().take(limit).collect::<String>().replace('|', "/")
}

/// "YYYY-MM-DD"
pub(crate) fn date(s: &str) -> Option<Date> {
    Date::strptime("%Y-%m-%d", s).ok()
}

pub(crate) fn today() -> Date {
    Zoned::now().date()
}

pub(crate) fn day(v: &Value) -> R<Date> {
    date(v.as_str().unwrap_or("")).ok_or("invalid date".into())
}
