# Contributing

1. Open an issue first for anything larger than a small fix.
2. Run `cargo test` and `cargo deny check`.
3. Add an assertion in `src/tests.rs` for new behaviour, and a line under a new version in `CHANGELOG.md`.

Keep it small: no Node.js, no CDN, `textContent` instead of `innerHTML`, all writes through `Config::act`. User-facing text exists in English and Indonesian.

Contributions are accepted under AGPL-3.0-only.
