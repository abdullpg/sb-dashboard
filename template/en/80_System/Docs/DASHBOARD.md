# Dashboard

Run from the vault folder:
```sh
80_System/Scripts/sb-dashboard          # prints the web link ; Ctrl+C stops
80_System/Scripts/sb-dashboard tray     # same, plus a system tray icon
```
On Windows the file is `sb-dashboard.exe`. Start at login: `sb-dashboard init <vault-folder> --autostart`.

- **Does:** tasks, Inbox capture and processing, daily note, search (`/`), money, themes, languages.
- **Safe:** atomic writes, old versions kept in `80_System/history.db` (restore from **History**), localhost only.
- **Edit:** tasks, transactions, notes and settings. Notes are never deleted from the dashboard.
- **Config:** [dashboard.toml](../dashboard.toml).

## CLI
`sb-dashboard state` · `search <text>` · `task|toggle|capture|money|inbox|daily '<json>'`, examples in [AI_INSTRUCTIONS](../../AI_INSTRUCTIONS.md).

The browser needs the access link once: `sb-dashboard link`.

## Backup and lock
`backup <folder> --encrypt` · `restore-backup <file> <empty folder>` · `lock` · `unlock` (all run as `80_System/Scripts/sb-dashboard …`). The passphrase cannot be recovered. Locked private notes are not visible in Obsidian until `unlock`.
