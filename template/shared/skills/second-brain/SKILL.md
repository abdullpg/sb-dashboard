---
name: second-brain
description: "Use when working in this Second Brain vault - capturing ideas, adding or completing tasks, recording money, processing the Inbox, creating or finding notes, answering questions from the vault, or applying template updates."
---

# Second Brain

Rules and write commands are in `AI_INSTRUCTIONS.md`; naming and frontmatter in `80_System/Docs/RULES.md`. Read them once per session. Reply in the owner's language.

Below, `sb` means `80_System/Scripts/sb-dashboard` (`.exe` on Windows).

## Find before you write
1. `sb state` for the current picture.
2. `sb search "term"` for existing notes. Try a synonym and the other language before deciding nothing exists.
3. Open only the part you need.

## Write
- Tasks, money, Inbox and daily note go through `sb` (atomic, backed up).
- Other notes: copy a template from `80_System/Templates/`, fill `source` honestly, link at least one `[[note]]`.
- Extend an existing note rather than creating a near copy.
- Read the result back.

## Process the Inbox
Propose one list: item, destination, reason. Wait for approval. Then `sb inbox`. Never delete.

## Answer questions
Name the files you used. If the vault does not say, say that; do not fill the gap from memory without labelling it.

## Template updates
`sb update` lists them. Show the owner what differs and apply only the files they approve, one by one: `sb update '{"file":"README.md","choice":"apply"}'` (or `"keep"`).

## Before saying done
Changes read back, new links point to real files, meaningful changes logged in `70_AI/Logs/YYYY-MM-DD.md`, unfinished work handed off in `70_AI/Handoffs/`.
