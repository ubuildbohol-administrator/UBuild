# Architecture

```
Browser ──cookie──▶ SvelteKit server ──Bearer token──▶ Rust API ──role ubuild_api──▶ PostgreSQL (row level security)
   │                    └── Supabase Auth                  └── Supabase Storage (private bucket)
   ├── uploads and public images ────────────────────────▶ Rust API
   └── "something new arrived" ◀── Supabase Realtime (private channel per person)
```

- **The website renders on the server** and works without scripts for reading, signing in and registering. Browser code calls
  `/api/...` on the same site; that proxy adds the token from the `httpOnly` cookie, so page scripts cannot read the refresh token.
- **Uploads skip the website**, because Vercel limits request bodies. The page asks `/session/token` for the short-lived access token and sends
  the file straight to the API.
- **The API** holds validation, authorisation, image processing, Markdown rendering, caching and scheduled jobs.
- **PostgreSQL** holds everything that must be atomic: votes, counters, review decisions, invitations, archiving. These are functions in the
  `app` schema, which Supabase does not expose.

## Projects and versions

A project points to its published version. Editing a published project creates a new draft version, and the public keeps seeing the old one
until a moderator approves the new one. Team changes do not need review.

States: draft → pending review → published or rejected (with a reason, then resubmitted) → archived.

## Images

The API reads the real format, limits size and dimensions, applies the camera's rotation, and re-encodes to WebP in three
widths. That also drops location data. Files live in a private bucket: images of published projects are served by the API with long cache times, draft
images only to the team and moderators.

## Caching

Public JSON is cached in the API for up to 30 seconds with an ETag, and dropped when something changes it. Everything personal is sent
with `no-store`, and pages with `private`. Each API instance has its own cache and its own rate limits.

## Adding a module later

Events, mentoring or job boards would each get their own tables with policies, one handler file, one route folder. Shared pieces to reuse:
`app.require_participant`, `app.audit`, `app.notify`, and reports by `target_type`.

## API reference

`backend/openapi.json`, also served at `/openapi.json`. Success is `{"data": …}`, lists add `"meta": {page, per_page, total}`, and errors are
`{"error": {"code", "message", "fields"?}}`.
