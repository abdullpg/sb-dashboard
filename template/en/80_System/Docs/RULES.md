# RULES

## Naming
- Top folders `NN_Title_Case`, subfolders `Title_Case`.
- Time-based files use ISO dates: `2026-01-31.md`, `2026-W05.md`, `2026-01.md`.
- Projects: folder `Name/` with main note `Name.md`. Avoid `/ \ : * ? " < > |`.

## Frontmatter
```yaml
---
type: knowledge
status: draft        # draft | active | done | archived
created: 2026-01-31
source: human        # human | ai-draft | ai-verified | external | unverified
---
```

## Sources
`human` written by the owner · `ai-draft` unchecked AI text · `ai-verified` checked, URL recorded · `external` quoted or summarised, reference required · `unverified` do not base decisions on it.

## Links, tasks, money, secrets
- Every permanent note links to at least one other note with `[[...]]`.
- Task format: `- [ ] Action [[Project]] 📅 YYYY-MM-DD`, only in `Tasks.md`.
- Money amounts are whole numbers without separators; type is `income` or `expense`.
- No passwords, keys or tokens in notes. Record only where they are kept.
- Do not delete; move to `90_Archive/`.
