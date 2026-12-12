# sb-dashboard — a local Second Brain

**English** · [Bahasa Indonesia](README.id.md)

**Notes, tasks and money in plain files on your own computer, run by one small program.** No account, no cloud, no Node.js, no Docker.

[![build](https://github.com/abdullpg/sb-dashboard/actions/workflows/build.yml/badge.svg)](https://github.com/abdullpg/sb-dashboard/actions/workflows/build.yml) [![release](https://img.shields.io/github/v/release/abdullpg/sb-dashboard)](https://github.com/abdullpg/sb-dashboard/releases) [![license](https://img.shields.io/badge/license-AGPL--3.0-blue)](LICENSE)

![The dashboard with sample data: priorities, inbox, tasks and this month's money](docs/dashboard.png)

## What you get
- **A ready vault** that opens in Obsidian: folders, templates and a guide.
- **A dashboard** in your browser, plus a tray icon and command line: priorities, Inbox, tasks, projects, search, editor.
- **Money tracking** for personal and business books: accounts, budgets, savings goals, bills, monthly reports.
- **Safety nets:** version history, encrypted backup, and a private folder you can lock.
- **AI agents, optional:** instructions and skills for Claude Code, OpenCode, Codex and Gemini CLI.
- English and Indonesian, light and dark.

## Quick start
Download your system from [Releases](https://github.com/abdullpg/sb-dashboard/releases), unpack it, then:

**Linux and macOS**
```sh
./sb-dashboard init ~/SecondBrain
~/SecondBrain/80_System/Scripts/sb-dashboard tray
```
**Windows** (PowerShell)
```powershell
.\sb-dashboard.exe init $HOME\SecondBrain
& "$HOME\SecondBrain\80_System\Scripts\sb-dashboard.exe" tray
```
Open the link it prints (`sb-dashboard link` shows it again).

The programs are not code signed. Windows: *More info* → *Run anyway*. macOS: `xattr -d com.apple.quarantine sb-dashboard`. The tray on Linux needs StatusNotifierItem (KDE, or GNOME with AppIndicator).

**From source** (needs [Rust](https://rustup.rs) 1.89+): `./setup.sh ~/SecondBrain`, or `.\setup.ps1 $HOME\SecondBrain` on Windows.

`init` asks for the language (`--lang en|id`), AI agents (`--tools`), local git history (`--git`) and start at login (`--autostart`). It never overwrites existing files.

**Everything else is in the [complete guide](template/en/80_System/Docs/GUIDE.md):** daily use, money setup, settings, commands, updates, troubleshooting.

## Your data
| Data | Stored as |
|---|---|
| Notes, tasks | Markdown |
| Money | SQLite, kept in step with monthly Markdown tables you can edit |
| Old versions | SQLite history |

```sh
sb-dashboard backup /path/outside/vault --encrypt    # consistent snapshot, databases included
sb-dashboard restore-backup <file> <empty folder>    # also how you move to another computer
sb-dashboard lock                                    # encrypt the private folder
sb-dashboard unlock
```
Encryption uses the [age](https://age-encryption.org) format. **A forgotten passphrase cannot be recovered.**

## Privacy and security
- The program makes no connection to the internet. The dashboard listens on `127.0.0.1` only and needs an access key.
- `99_Private/` is never read by the program and is ignored by git. That is not encryption: other programs running as you can still open it until you `lock` it.
- AI agents you choose to use send what they read to their own providers.
- No outside security audit has been done. See [SECURITY.md](SECURITY.md).

## Status
Young project, not yet widely tested. Windows and macOS builds pass the automated test but have had little hands-on use. There is no phone app and no sync. Bug reports are welcome in [Issues](https://github.com/abdullpg/sb-dashboard/issues).

Search was measured on Linux with 12 threads at about 30 to 60 ms over 20,000 notes.

## Contributing
See [CONTRIBUTING.md](CONTRIBUTING.md) and [CHANGELOG.md](CHANGELOG.md). Built with help from AI (Claude).

```
src/       Rust program        ui/    dashboard (plain HTML, CSS, JS)
template/  vault contents      tests in src/tests.rs
```

## License
[GNU AGPL-3.0-only](LICENSE). Use, study, share and change it. If you distribute it, or let others use a modified version over a network, publish your source under the same license. No warranty. What you write in your vault is yours.

Fonts: [Literata](ui/fonts/OFL-Literata.txt) and [IBM Plex Sans](ui/fonts/OFL-IBMPlexSans.txt), SIL Open Font License 1.1.
