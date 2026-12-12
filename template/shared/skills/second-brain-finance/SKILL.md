---
name: second-brain-finance
description: "Use when recording income or expenses, reading money records, budgeting, savings goals, subscriptions or a monthly money report."
---

# Money
- Record with `sb-dashboard money`; amounts are whole numbers; Personal and Business never mix.
- `money.db` and the monthly Markdown tables mirror each other; editing either works. Fix any line reported as unreadable before adding more.
- Types: `income` (category = source), `expense`, `transfer` (account = from, category = to).
- Correct with `money_edit` / `money_delete` (ids come from `sb-dashboard state`), only after the owner agrees.
- Accounts, goals, recurring bills and category budgets are defined in `80_System/dashboard.toml`.
- `sb-dashboard report '{"book":"Personal","month":"2026-01"}'` writes a monthly report.
- Never guess a missing amount, date or category. Ask.
- Monthly report: income, expenses, difference, largest categories, against the budget in `dashboard.toml`. Purchase plans live in `60_Money/Personal/Planning/`.
- Describe and compare; do not give investment or tax advice as fact.
