# Changelog

Format follows [Keep a Changelog](https://keepachangelog.com); versions follow [SemVer](https://semver.org).

## [0.1.1] - 2026-12-12
### Security
- `init --git`: private files are checked before anything is added to git; a `root`, `history` or `ledger` setting that differs from the default can no longer bypass the check.

## [0.1.0] - 2026-12-12
First public release.

### Added
- Single `sb-dashboard` program: web dashboard, system tray and command line. No Node.js, no network calls.
- `init` creates a ready vault (English or Indonesian): folders, templates, guides, AI agent instructions and skills; optional git history and start at login.
- Dashboard: daily priorities, Inbox processing, tasks, projects, editor, search, light and dark theme.
- Money: personal and business books, accounts, transfers, budgets, goals, recurring bills, monthly reports. SQLite kept in step with Markdown tables.
- Version history with restore; atomic writes; per-file confirmation for template updates.
- `backup` / `restore-backup` (consistent database snapshot, optional age encryption) and `lock` / `unlock` for the private folder.
- Complete guide in every vault.

### Security
- Listens on `127.0.0.1` only, access key required, strict Content Security Policy.
- The tray opens the browser with a single-use ticket, and only after the server on the port proves it belongs to this vault.
- Key, backup and database snapshot files are created owner-only; snapshots never leave the vault unencrypted.
- `init --git` verifies that private files are ignored before committing.
- Private folders are matched case-insensitively.
- Known limit: the single-use login ticket is visible in the process list (see SECURITY.md).

### Known limits
- Windows and macOS builds pass the automated tests but have had little hands-on use.
- Binaries are not code signed.
- No outside security audit.
