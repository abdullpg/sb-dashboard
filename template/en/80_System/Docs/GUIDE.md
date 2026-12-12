# Second Brain — complete guide

## Contents
1. Idea · 2. Install · 3. Folders · 4. Daily use · 5. Dashboard · 6. Money · 7. Notes and Obsidian · 8. Safety · 9. AI agents · 10. Settings · 11. Commands · 12. Updates and several computers · 13. Troubleshooting · 14. Limits

## 1. Idea
Everything is a file on your computer. Notes and tasks are Markdown. Money is kept in a small database that stays in step with Markdown tables. A single program, `sb-dashboard`, gives you a web dashboard, a tray icon and a command line. Nothing is sent to the internet.

Below, `sb` means `80_System/Scripts/sb-dashboard` inside your vault (`sb-dashboard.exe` on Windows).

## 2. Install
| Way | Command |
|---|---|
| Release download | `./sb-dashboard init ~/SecondBrain` |
| From source, Linux or macOS | `./setup.sh ~/SecondBrain` |
| From source, Windows PowerShell | `.\setup.ps1 $HOME\SecondBrain` |

In a terminal, `init` without options asks for: folder, language (`--lang en|id`), AI agents (`--tools claude,opencode,codex,gemini|all|none`), local git history (`--git`), start at login (`--autostart`). It never overwrites existing files.

Then run `sb` and open the link it prints. The link holds an access key; your browser remembers it, so you need it once. `sb link` prints it again.

- **Tray:** `sb tray`. Linux needs StatusNotifierItem support (KDE, or GNOME with AppIndicator).
- **As an app window:** open the dashboard in Chrome or Edge, then *Install page as app*.

## 3. Folders
| Folder | Put here |
|---|---|
| `00_Inbox` | anything new, unsorted |
| `10_Self` | identity, goals, habits, journal, decisions, learning |
| `20_Work` | projects, the task list, business |
| `30_Knowledge` | permanent notes, sources, topic maps |
| `40_Research` | active and completed research |
| `50_Writing` | ideas, drafts, published |
| `60_Money` | transactions, reports, plans |
| `70_AI` | context, handoffs, logs for AI agents |
| `80_System` | settings, templates, guides, the program |
| `90_Archive` | finished or inactive things |
| `99_Private` | your own; the program never reads it |

## 4. Daily use
- **Morning:** *Today* tab, write one to three priorities.
- **During the day:** capture thoughts (press `n`). Do not sort yet.
- **Evening:** process the Inbox.
- **Weekly:** copy the *Weekly Review* template; give every active project a next action.
- **Monthly:** *Monthly Review*, then *Save monthly report* under Money.

## 5. Dashboard
| Area | What it does |
|---|---|
| Top bar | language, settings, theme (auto, light, dark) |
| Today / All | only what matters today, or everything |
| Search (`/`) | every word you type must appear in the note; `Esc` clears |
| Capture (`n`) | saves a new note to the Inbox |
| Priorities | creates today's note once; edit it afterwards by clicking it |
| Inbox | per item: make task, knowledge, research, writing idea, or archive. Files are moved, never deleted or overwritten |
| Tasks | add with project and due date; tick, edit, delete. Overdue items are highlighted |
| Sections | active projects, research, writing, goals, AI activity |
| Click a note name | opens an editor; saving is refused if the file changed meanwhile |
| Template updates | new versions of system files, one confirmation per file |
| History | restore an earlier version of a file the program changed |

**Tasks** live in `20_Work/Tasks/Tasks.md`, one per line: `- [ ] Call the supplier [[Project]] 📅 2026-02-01`.

**Projects:** `20_Work/Projects/Name/Name.md` from the *Project* template. The dashboard reads `status`, `deadline` and the line `**Next action:**`.

## 6. Money
Two separate books by default: `Personal` and `Business`. Amounts are whole numbers.

| Type | Category means | Account means |
|---|---|---|
| income | source of the money | where it arrived |
| expense | what it was for | where it was paid from |
| transfer | destination account | origin account |

Define accounts, goals, bills and budgets in Settings (`dashboard.toml`):
```toml
[budget]
Personal = 3000000

[category_budget.Personal]
food = 1500000

[[account]]
name = "bank"
book = "Personal"
opening = 2000000

[[account]]
name = "cash"

[[goal]]
name = "Emergency fund"
target = 10000000
account = "bank"

[[recurring]]
name = "Internet"
amount = 300000
day = 5
category = "bills"
account = "bank"
```
- **Balance** = opening balance plus all transactions up to this month.
- Once a book has accounts, a misspelled account name is refused.
- **Goal** progress is the balance of its account.
- A **bill** counts as paid when this month has an expense whose description equals the bill name; *Record payment* does that for you.
- The tables are in `60_Money/<book>/Transactions/YYYY-MM.md`. You may edit them in Obsidian. An unreadable row is reported and the file is left untouched until you fix it.

## 7. Notes and Obsidian
Open the vault folder in Obsidian as usual. Templates are in `80_System/Templates` (core *Templates* plugin). `Dashboard.md` uses the community *Tasks* plugin and *Bases*.

Frontmatter used here: `type`, `status`, `created`, `source` (`human`, `ai-draft`, `ai-verified`, `external`, `unverified`). Link notes with `[[...]]`.

## 8. Safety
| Protection | What it covers | What it does not |
|---|---|---|
| Listens on `127.0.0.1` with an access key | other computers and other users | programs running as you |
| Atomic writes and history | bad edits through the program | edits made directly in other editors are recorded only when the program later replaces the file |
| `99_Private` | ignored by the program and git | any program running as you can still open it |
| `lock` | real encryption while locked | files are readable again after `unlock` |

**Backup**
```sh
sb backup /another/drive --encrypt
sb restore-backup <file> <empty folder>
```
The snapshot includes notes and databases, not the program, key or `.git`. Without `--encrypt`, unlocked private files are left out. Test a restore once.

**Private safe**
```sh
sb lock       # 99_Private becomes 99_Private.age
sb unlock     # files come back; the archive is kept as 99_Private.age.previous
```
**A forgotten passphrase cannot be recovered.** Deleted originals may remain on disk, so also use full-disk encryption. The format is [age](https://age-encryption.org).

Keep passwords and API keys in a password manager, not in notes.

## 9. AI agents
`AI_INSTRUCTIONS.md` is the rule book. Skills: `second-brain` and `-planning`, `-research`, `-review`, `-writing`, `-finance`, `-learning`, `-business`, plus `anti-slop`. Agents: librarian, researcher, editor, planner, finance, strategist, tutor, critic.

Claude Code and OpenCode are set to ask before touching `99_Private`; Gemini CLI is told to ignore it; Codex only has the written rule. Ask an agent, for example: "process my inbox", "add a task for Friday", "monthly money summary".

## 10. Settings (`80_System/dashboard.toml`)
| Key | Meaning |
|---|---|
| `lang`, `currency` | `en` or `id`; currency code for display |
| `root`, `port` | vault folder relative to this file; web port (restart after changing) |
| `tasks`, `inbox`, `money`, `daily`, `daily_template` | where things live |
| `backups`, `history`, `ledger` | lock folder, history database, money database |
| `books` | money books |
| `exclude`, `private` | folders not listed; folders never read |
| `[move_to]` | destinations of the Inbox buttons |
| `[[source]]` | a dashboard section: `title`, `folder`, optional `type`, `hide_status`, `limit` |

Plain keys must come before the first `[table]`. Paths must stay inside the vault.

## 11. Commands
| Command | Does |
|---|---|
| `sb` / `sb tray` | web server, with or without tray icon |
| `sb link` | web link with key |
| `sb state` | summary as JSON |
| `sb search "words"` | search |
| `sb history` | latest versions; then `sb restore '{"id":12}'` |
| `sb update` | template files with a new version |
| `sb task '{"text":"…","project":"…","due":"2026-02-01"}'` | add a task |
| `sb capture '{"text":"…"}'` | add to Inbox |
| `sb daily '{"p1":"…","p2":"…"}'` | create today's note |
| `sb money '{"book":"Personal","type":"expense","amount":25000,"date":"2026-02-01","category":"food","account":"cash"}'` | record money |
| `sb report '{"book":"Personal","month":"2026-02"}'` | write a monthly report |
| `toggle`, `task_edit`, `task_delete`, `money_edit`, `money_delete`, `inbox`, `write` | used by the dashboard; take ids or lines from `sb state` |
| `backup`, `restore-backup`, `lock`, `unlock` | section 8 |

In PowerShell, quote JSON with single quotes and escape inner quotes as `\"` if your version requires it.

## 12. Updates and several computers
- **New version:** run its `init` on your vault again, then approve changed files under *Template updates*. Settings, tasks and context are never offered for replacement.
- **Move:** `backup --encrypt` on the old computer, `restore-backup` on the new one, then `init` on that folder.
- **Sync:** sync the Markdown files; leave out `*.db*`, `80_System/.key` and `80_System/Scripts`. Avoid editing the same month's money table on two computers at once.

## 13. Troubleshooting
| Problem | Fix |
|---|---|
| "open the link shown by: sb-dashboard link" | run `sb link` and open it |
| Port already in use | another copy is running, or change `port` |
| No tray icon on GNOME | enable the AppIndicator extension |
| "fix this line in Markdown first" | correct the named line in the money table |
| "file changed, reload the page" | reload; someone else edited the file |
| Program will not start after editing settings | the message names the line; fix it in a text editor |
| Windows SmartScreen / macOS warning | release files are unsigned: *Run anyway*; `xattr -d com.apple.quarantine sb-dashboard` |

## 14. Limits
Single user. No phone app. Whole-number amounts. History is not pruned. Windows and macOS builds have had far less testing than Linux. No outside security audit.
