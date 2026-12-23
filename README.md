# UBuild

A showcase of what students and alumni of the University of Bohol build. Members publish projects, moderators review them,
and the community votes and reviews. A leaderboard runs from Monday to Monday, Philippine time.
Ten senators, appointed by the main administrator, choose one project a week for the Spotlight billboard. Administrators write the blog.

| Part | Built with | Folder |
| --- | --- | --- |
| Website | SvelteKit 3, Svelte 5, TypeScript, Tailwind | `frontend/` |
| API | Rust, Axum, SQLx | `backend/` |
| Database, sign-in, files, live notifications | Supabase | `supabase/` |

More: [architecture](docs/ARCHITECTURE.md), [voting rules](docs/RULES.md), [security and privacy](docs/SECURITY.md),
[deployment](docs/DEPLOYMENT.md), [performance](docs/PERFORMANCE.md).

## Run it on your computer

You need Docker, Node 22.17 or newer, and the [Supabase CLI](https://supabase.com/docs/guides/local-development/cli/getting-started).
Rust is optional: `scripts/cargo.sh` runs it in a container.

```sh
supabase start                # database with all migrations and invented sample data
sh scripts/dev-env.sh         # writes .env and frontend/.env for local use

docker build -t ubuild-rust -f backend/Dockerfile.dev backend   # once
sh scripts/cargo.sh run       # API on http://localhost:8080

cd frontend && npm ci && npm run dev    # website on http://localhost:5180
```

Or run both as production images on http://localhost:3000: `docker compose up --build`.

Sample accounts are `admin@`, `moderator@`, `ana@`, `ben@`, `cara@`, `dan@` and `pending@ubuild.test`. Their password is in
the first lines of `supabase/seed.sql`. Emails the app sends arrive at http://localhost:54324.
`supabase db reset` returns everything to the sample data.

On Windows, run the `sh` scripts from Git Bash.

## Test it

```sh
sh scripts/cargo.sh fmt --check
sh scripts/cargo.sh clippy --all-targets -- -D warnings
sh scripts/cargo.sh test                # unit and integration tests, against the local database

cd frontend
npm run check && npm test               # types, units and components
npx playwright test                     # whole workflows in Chrome, desktop and phone, with accessibility checks
```

The browser tests need the API running. GitHub Actions runs all of this on every pull request.

## Change it

- **Database:** add a file with `supabase migration new <name>`. Never edit a migration that is already deployed.
- **API:** the contract is generated from the code. After changing it, run
  `sh scripts/cargo.sh run -q -- openapi > backend/openapi.json`, then `npm run types` in `frontend/`.
- **Departments, categories and tags** are data. Administrators edit them on the website.
