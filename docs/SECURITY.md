# Security and privacy

## Who may do what

| Layer | What it enforces |
| --- | --- |
| SvelteKit server | Keeps the session in `httpOnly`, `SameSite=Lax` cookies, checks `Origin` on every change, sends the content security policy. Hides buttons, but decides nothing. |
| Rust API | Verifies each token's signature, issuer, audience, expiry and role. The person always comes from the token, never from the request. Validates all input and limits request rates. |
| PostgreSQL | The API connects as `ubuild_api`, which owns nothing and cannot bypass row level security. Rows are decided by policies on `app.uid()`, columns by grants, and workflows by functions that check the caller. |

`anon` and `authenticated`, the roles Supabase gives to browsers, have no access to any table. So the publishable key only opens Auth and
the private notification channel.

Row level security does **not** apply to `postgres` or the secret key. Never put either in `DATABASE_URL`. The API refuses to
start when its database role is a superuser or may bypass row security (`postgres` on Supabase may).

Functions marked `security definer` read past row level security. Each one filters or checks the caller itself. Review that first when changing one.

## Personal data (Data Privacy Act of 2012)

| Data | Why | Who can read it |
| --- | --- | --- |
| Name, department, affiliation | Shown with published work | Everyone, unless the profile is hidden |
| Student ID, birthdate, phone, middle name | To verify the affiliation; the student ID is also the number on the ID card | The person, and administrators. Every administrator view is logged, card requests included. |
| Email, password hash | To sign in | Supabase Auth |
| View records | To count views | Nobody. A keyed hash of address, browser and day, which cannot be turned back into an address without the key. |

Retention: view records 90 days, read notifications 180 days, closed reports 2 years. The maintenance job deletes them.

Deletion: a member asks in Settings, the main administrator confirms in the member's admin page, and the account and registration details are removed immediately. Supabase
backups keep a copy until they expire.

Registration never says that an email or student ID is taken. Logs contain method, path, status, duration and a request id,
never headers, query strings or bodies.

**The university still has to do:** name a data protection officer and their contact on `/privacy`, have the notice reviewed
by counsel, and check whether the National Privacy Commission requires registration.

## Reporting a vulnerability

Write privately to the maintainers. Do not open a public issue.

## Who may do what in Administration

One account is the main administrator (`profiles.is_ceo`, set only in the database). `app.require_role('owner')`, `app.require_over` and row level security enforce this, and the API checks it first.

| Task | Moderator | Administrator | Main administrator |
| --- | --- | --- | --- |
| Review projects, reports and reviews | Yes | Yes | Yes |
| Verify, reject and suspend members; Spotlight, blog, card requests | No | Yes | Yes |
| Publish their own project without a review, or approve one they are part of | No | No | Yes |
| Open, verify or suspend an account of the team | No | No | Yes |
| Roles, account deletion, Founder badge, themes, departments, categories, tags, audit log, leaderboard archive | No | No | Yes |
