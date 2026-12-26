# Deployment

Order: Supabase, then the API, then the website. Keep that order for updates too: a push to `main` deploys the API and the
website by itself, so run `supabase db push` first when there are new migrations.

## 1. Supabase

1. Create a project close to your users (Singapore for Bohol).
2. Apply the migrations. This never runs the seed file.
   ```sh
   supabase link --project-ref <ref>
   supabase db push
   ```
3. Give the API's role a password, in the SQL editor: `alter role ubuild_api login password '<long random password>';`
4. **Authentication settings.** `supabase/config.toml` only configures the local stack, so set these in the dashboard:
   - Site URL: the website's address. Redirect URLs: `https://<website>/**`.
   - Email confirmation on, secure password change on, minimum password length 8 with letters and digits.
   - Keep new sign-ups **allowed**: the UBuild API registers people through them. An account made around UBuild has no profile and can do nothing.
   - Email templates: paste `supabase/templates/confirmation.html`, `recovery.html`, and `code.html` (called Magic Link there). That one also carries the badge invitation; copy its subject from `supabase/config.toml` too. The links must keep pointing at `/auth/confirm`.
   - A real SMTP service. The built-in one is only for trying things out.
   - Signing keys: use asymmetric keys, and leave `SUPABASE_JWT_SECRET` unset.
5. **Raise the Auth rate limits.** Sign-ins come from the website's server, so Supabase sees one address for everyone. The
   [defaults](https://supabase.com/docs/guides/auth/rate-limits) are about 30 sign-ins and 150 token requests per five minutes per address, which a class of
   students exceeds. The website itself slows down repeated attempts per visitor and email. Supabase can also
   [forward visitor addresses](https://supabase.com/docs/guides/auth/rate-limits/ip-forwarding), but that needs a secret key on the website's server, which UBuild avoids.
6. Take backups. The free plan has none you can rely on.

## 2. API (any container host)

Build `backend/Dockerfile`, health check path `/health/ready`. Variables are explained in `backend/.env.example`.

- `DATABASE_URL`: copy the **session pooler** host from the dashboard's Connect panel. The user is `ubuild_api.<project-ref>`
  ([docs](https://supabase.com/docs/guides/database/connecting-to-postgres)), port 5432, with `?sslmode=require`.
- `DB_MAX_CONNECTIONS` times the number of instances must stay below the pooler's limit.
- `ALLOWED_ORIGINS`: the website's address, without a slash at the end. Uploads fail when this is wrong.
- `CLIENT_IP_HEADER`: the header in which the host's proxy puts the visitor's address, `x-real-ip` on
  [Railway](https://station.railway.com/questions/which-header-should-i-rely-on-for-real-c-d78a6f96). Leave it empty if the host does not overwrite copies sent by visitors.
- `PORT` is respected; [Railway](https://docs.railway.com/deployments/healthchecks) sets it for you.

Run one instance to begin with. More are safe (the jobs take a database lock), but rate limits then count per instance and the cache of one can
be up to 30 seconds behind another. Requests get up to 30 seconds to finish on shutdown.

## 3. Website

**Vercel:** import `frontend/` as the root folder and set the variables from `frontend/.env.example`. The build picks the
[Vercel adapter](https://svelte.dev/docs/kit/adapter-vercel) by itself. Choose the region nearest to the API.

**Container:** build `frontend/Dockerfile` and also set `ORIGIN=https://<website>`. Behind a proxy set
[`ADDRESS_HEADER`](https://svelte.dev/docs/kit/adapter-node), or every visitor shares one rate limit.

`GITHUB_TOKEN` is optional: project pages show the languages of a public GitHub repository, and without a token GitHub allows 60 lookups an hour
per address, which Vercel shares between sites. Use a token with **no permissions**, or the languages of private repositories could show.

`PROXY_SECRET` must equal the API's. The Supabase **secret** key never goes here.

## 4. First administrator

Register on the website, confirm the email, then run once in the SQL editor: `select app.bootstrap_admin('you@example.com');`
It refuses when an administrator exists. Further staff are appointed on the website.

## Releases

1. Migrations first (`supabase db push`), written so the running version keeps working: add, deploy, then remove in a later release.
2. Then the API, then the website.
3. To undo code, redeploy the previous image. To undo a migration, write a new one.

## Watch

- `/health/live` (process) and `/health/ready` (database).
- Logs are JSON, one line per request with an id that is also in the `x-request-id` response header. Alert on `"level":"ERROR"` and on many
  `"target":"security"` lines.
- After each Monday 00:00 Philippine time, the new week appears under Past winners within ten minutes.
