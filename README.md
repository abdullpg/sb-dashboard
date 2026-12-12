# sb-dashboard — a local Second Brain

**English** · [Bahasa Indonesia](README.id.md)

A Markdown vault (works with Obsidian) for tasks, notes, research, writing and money, with a small web dashboard, system tray icon and CLI in a single Rust binary.

- Your data is plain `.md` files on your own computer. The server listens on `127.0.0.1` only.
- Tasks, Inbox capture and processing, daily note, search, money, light and dark themes, English and Indonesian.
- A CLI and instruction files (`AI_INSTRUCTIONS.md`, `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`) for AI agents.
- Atomic writes; every previous version is kept in a SQLite (WAL) history you can restore from.
- Money: accounts and balances, transfers, income sources, category budgets, savings goals, recurring bills, 6-month trend, monthly reports.
- Edit tasks, transactions, notes and settings in the dashboard.

**[Complete guide](template/en/80_System/Docs/GUIDE.md)**

## Install

Download a build from [Releases](https://github.com/abdullpg/sb-dashboard/releases), or build from source.
**From a release:** download the file for your system from the Releases page, unpack it and run:
```sh
./sb-dashboard init ~/SecondBrain            # add --lang id and/or --autostart
~/SecondBrain/80_System/Scripts/sb-dashboard tray
```
**From source** (needs [Rust](https://rustup.rs) 1.89+):
```sh
./setup.sh ~/SecondBrain        # Linux, macOS
.\setup.ps1 ~\SecondBrain       # Windows PowerShell
```
Then open the link it prints (`sb-dashboard link` shows it again). Open it once per browser.

Run `init` with no options in a terminal and it asks you:

| Question | Flag | Default |
|---|---|---|
| Folder for your notes | first argument | `~/SecondBrain` |
| Language | `--lang en\|id` | `en` |
| AI agents: claude, opencode, codex, gemini | `--tools` | `all` |
| Local git history (never auto-commits or pushes) | `--git` | no |
| Start at login | `--autostart` | no |

`init` never overwrites existing files.

## Windows and macOS
**Windows** (PowerShell, in the folder where you unzipped the release):
```powershell
.\sb-dashboard.exe init $HOME\SecondBrain --autostart
& "$HOME\SecondBrain\80_System\Scripts\sb-dashboard.exe" tray
```
SmartScreen warns about unsigned programs: *More info* → *Run anyway*.

**macOS**: use a release, or build with `xcode-select --install`, [Rust](https://rustup.rs) and `./setup.sh ~/SecondBrain`. Then `~/SecondBrain/80_System/Scripts/sb-dashboard tray`.

## Moving to another computer
`sb-dashboard backup <folder> --encrypt` on the old one, `sb-dashboard restore-backup <file> <empty folder>` on the new one, then `init` on that folder to add the program for that system. To sync continuously, sync the Markdown files and leave out `*.db*`, `.key` and `80_System/Scripts`; each computer rebuilds `money.db` from the tables.

## Large vaults
Search needs every word you type (any order) and scans in parallel; there is no index to maintain. Measured on Linux with 12 threads: about 30 to 60 ms over 20,000 notes (85 MB). Slower disks, fewer cores or antivirus scanning will be slower.

## Updating
Get the new version and run `init` again. New files are added; files that changed in the new version appear under **Template updates** in the dashboard (or `sb-dashboard update`), where you compare and approve them one at a time. Settings, tasks and your context file are never offered for replacement.

## AI agents
| Agent | Gets |
|---|---|
| Claude Code | `CLAUDE.md`, `.claude/skills`, `.claude/agents` |
| OpenCode | `AGENTS.md`, `.claude/skills`, `.opencode/agents` |
| Codex | `AGENTS.md`, `.agents/skills` |
| Gemini CLI | `GEMINI.md` |

**Skills:** `second-brain` plus `-planning`, `-research`, `-review`, `-writing`, `-finance`, `-learning`, `-business`, and `anti-slop`.
**Specialist agents:** librarian, researcher, editor, planner, finance, strategist, tutor, critic.

| | Web and CLI | Tray |
|---|---|---|
| Linux | yes | needs StatusNotifierItem (KDE, or GNOME with AppIndicator) |
| Windows | yes | yes |
| macOS | yes | yes |

Release binaries are not code signed, so Windows and macOS will warn on first run. On macOS: `xattr -d com.apple.quarantine sb-dashboard`.

Settings (language, port, folders, currency, budget) live in `80_System/dashboard.toml`.

## Where data lives
| Data | Source | Also |
|---|---|---|
| Notes, tasks | Markdown | |
| Money | `60_Money/money.db` (SQLite) | monthly Markdown tables, kept in step both ways |
| Old versions | `80_System/history.db` (SQLite) | |

Edit a money table in Obsidian and the next read imports it. `money.db` can be deleted and is rebuilt from the tables. `history.db` cannot be rebuilt, so back it up with the folder. Both databases are ignored by git. Do not keep them on a network drive, and do not let a sync tool copy them while the program is running.

## Private folder
Put what AI must not touch in `99_Private/`. The dashboard and CLI never scan, search, show or edit it, and git ignores it. Claude Code and OpenCode are configured to ask you first; Gemini CLI is told to ignore it; Codex only gets the written rule. These are guard rails, not encryption: a program or shell command running as you can still read the files. Keep real secrets (passwords, keys) in a password manager.

## Backup and safe
```sh
sb-dashboard backup /path/outside/vault --encrypt    # consistent snapshot, databases included
sb-dashboard restore-backup <file> <empty folder>
sb-dashboard lock      # encrypt 99_Private into 99_Private.age
sb-dashboard unlock
```
Encryption uses the [age](https://age-encryption.org) format with a passphrase typed in the terminal only. **A forgotten passphrase cannot be recovered.** While locked, private notes are not visible in Obsidian or to any program; while unlocked they are ordinary files again. Originals are removed only after the encrypted copy has been decrypted and compared; deleted data may still be recoverable from the disk, so use full-disk encryption too. Without `--encrypt`, unlocked private files are left out of the backup.

Everything else stays plain Markdown and opens in Obsidian as usual.

## Security
The server only listens on `127.0.0.1` and needs an access key kept in `80_System/.key`, readable by you only, so other users of the computer cannot open your data. Programs running as you can. Do not expose it to a network.

## Source layout
```
src/       main.rs init.rs template.rs web.rs tray/ config.rs store.rs state.rs
           tasks.rs inbox.rs ledger.rs money.rs history.rs edit.rs vault.rs daily.rs notes.rs text.rs tests.rs
ui/        ui.html style.css icon.svg js/{i18n,util,money,render,editor,actions}.js
template/  vault contents used by `init` (en, id, shared/{skills,agents})
```
`cargo test && cargo build --release`. Every write goes through `Config::act` (`src/store.rs`). Pushing a `v*` tag builds release binaries.

## License
[GNU AGPL-3.0-only](LICENSE). You may use, study, share and change it. If you distribute it, or let others use a modified version over a network, you must publish your source under the same license. It comes with no warranty. The license covers the program; the notes you write in your vault are yours.

Bundled fonts: [Literata](ui/fonts/OFL-Literata.txt) and [IBM Plex Sans](ui/fonts/OFL-IBMPlexSans.txt), SIL Open Font License 1.1.
