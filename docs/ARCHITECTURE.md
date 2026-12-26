# Architecture

```
Browser ──cookie──▶ SvelteKit server ──Bearer token──▶ Rust API ──role ubuild_api──▶ PostgreSQL (row level security)
   │                    └── Supabase Auth                  └── Supabase Storage (private bucket)
   ├── uploads, public pages, images ─────────────────────▶ Rust API
   └── "something new arrived" ◀── Supabase Realtime (private channel per person)
```

- **The website renders on the server** and works without scripts for reading, signing in and registering. Browser code calls
  `/api/...` on the same site; that proxy adds the token from the `httpOnly` cookie, so page scripts cannot read the refresh token.
- **Public pages skip the website after the first one** (`lib/public.ts`). The first page is rendered on the server; later clicks ask the API
  directly, without any token. Anything personal still goes through `/api`. If the API's address is unreachable, `/api` is the fallback.
- **Uploads skip the website**, because Vercel limits request bodies. The page asks `/session/token` for the short-lived access token and sends
  the file straight to the API.
- **The API** holds validation, authorisation, image processing, Markdown rendering, caching and scheduled jobs.
- **Codes by email** (optional per person) are enforced by the API: it refuses sessions that were opened with only a password, which the
  token's signed `amr` claim shows. Every request also checks that its session still exists, so signing a device out works at once.
- **PostgreSQL** holds everything that must be atomic: votes, counters, review decisions, invitations, archiving. These are functions in the
  `app` schema, which Supabase does not expose.

## Projects and versions

A project points to its published version. Editing a published project creates a new draft version, and the public keeps seeing the old one
until a moderator approves the new one. Team changes do not need review.

States: draft → pending review → published or rejected (with a reason, then resubmitted) → archived, which the website calls private:
the owner or a moderator switches a published project between the two.

## Spotlight, blog and people

- The Spotlight shows one project. Up to ten senators vote during the week (`app.vote_spotlight`), and `app.spotlight` works out the winner of the last finished week when it is read, so no job has to run on Monday. It only takes published projects whose owner is verified. Votes are secret: no role can read `spotlight_votes`.
- Blog posts are written by administrators, as Markdown. Row level security lets everyone else read published posts only.
- People search lists verified people with a public profile, needs two letters, and never returns the whole list.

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
