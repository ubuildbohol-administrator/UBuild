# Performance report

Measured on 22 December 2026, on one Windows 11 laptop (12 threads, 16 GB, Docker Desktop with 7.6 GB). The API, database, website and
load generator **shared that machine** and other programs were running, so treat these as a comparison point, not as what a hosted
deployment will do. Nothing was measured over the internet, on a real phone, or on hosted Supabase.

Both services ran as the production images from `compose.yaml`.

## Pages

Lighthouse 13.9.1, median of three runs. The phone profile simulates slow 4G and a processor four times slower.

| Page | Device | Performance | LCP | Blocking time | CLS | Transferred |
| --- | --- | --- | --- | --- | --- | --- |
| Home | phone | 97 | 1.2 s | 200 ms | 0.001 | 201 KB |
| Discover | phone | 96 | 2.0 s | 190 ms | 0 | 238 KB |
| Project | phone | 93 | 1.4 s | 310 ms | 0.001 | 258 KB |
| Leaderboard | phone | 100 | 1.2 s | 80 ms | 0 | 213 KB |
| Home | desktop | 100 | 0.3 s | 0 ms | 0.001 | 199 KB |
| Leaderboard | desktop | 100 | 0.3 s | 0 ms | 0 | 213 KB |

Accessibility, best practices and SEO scored 100 on every page.

| Target | Result |
| --- | --- |
| LCP at most 2.5 s | Met on all measured pages |
| CLS at most 0.1 | Met |
| Lighthouse above 90 | Met |
| INP at most 200 ms | **Not measured.** It needs real visitors. Blocking time is only a hint. |

The sample projects have no pictures or few, so a page with five large screenshots will transfer more. Those load late and in the size the
screen needs.

### Seasonal themes

Measured on 23 December 2026, home page, phone profile, three runs each: 98 to 99 and LCP 1.7 s without a theme, 97 to 98 and LCP 1.8 s with
Christmas (2 KB more). Scrolling Discover with a processor four times slower ran at 145 to 160 frames a second without it and 118 to 128 with
it, and no task blocked the page for more than 50 ms. The falling pieces are fetched only after the page has loaded.

The borders around profile pictures came later that day, one file of 1 to 2 KB per theme. Discover on the same slowed phone profile, three
runs each while the computer was busier: 57, 68 and 91 frames a second with no theme, 71, 72 and 93 with the borders alone, and 57, 55 and 69
with borders and snow. Choosing a theme changes the page about 20 ms after the click, whatever the connection.

## API

k6, no pauses between requests, against 3,000 projects, 99,000 votes, 24,000 comments and 9,000 reviews. "Clients" are far busier than
people, who read for many seconds between clicks. One API container (512 MB limit) with 10 database connections. Response times in ms.

| Request | 10 clients: median | p95 | 50 clients: median | p95 |
| --- | --- | --- | --- | --- |
| Home | 2 | 10 | 5 | 20 |
| Discover | 6 | 84 | 5 | 30 |
| Search | 3 | 75 | 5 | 21 |
| Leaderboard | 3 | 12 | 5 | 23 |
| Project page | 43 | 84 | 142 | 238 |
| Comments | 11 | 28 | 134 | 189 |
| Vote | 18 | 36 | 83 | 111 |

| | 10 clients | 50 clients |
| --- | --- | --- |
| Public reading | 499 requests/s | 1,059 requests/s |
| Members, half of them voting | 612 requests/s | 986 requests/s |

- No request failed. Three votes were refused with 403 because the invented person owned the project, as they should be.
- After about 13,000 concurrent votes on 60 projects, every counter equalled the number of active votes.
- Memory: API 45 to 80 MB, PostgreSQL about 325 to 435 MB.
- **The database's processor is the limit** (about five to seven cores at 50 clients), not the API or its connections. Small hosted databases have one or
  two cores, so expect a fraction of these numbers there. Home, discover, search and leaderboard mostly come from the 30 second cache.

## What the measurements changed

| Finding | Change | Effect |
| --- | --- | --- |
| "Related projects" checked row security for every candidate | Moved into `app.related`, which reads published rows only | 95 ms to about 10 ms; 509 to 968 requests/s |
| Department icons were built by scripts, about 50 on a leaderboard | One shared SVG file | Together, phone |
| Visitors downloaded the account menus | Loaded for signed-in people only | scores rose from 78–88 to 93–100 |

## Known costs

- Finding related projects still reads all published projects. Limit it to shared tags when there are tens of thousands.
- Archiving reads all votes up to that week: 29 weeks took about 25 s together with this data, so under a second for the one week that is due.

## Repeat it

```sh
supabase db reset
docker exec -i supabase_db_ubuild psql -U supabase_admin -d postgres < load/data.sql   # local database only
docker compose up -d --build --wait
node load/tokens.mjs > load/tokens.txt
sh load/run.sh public 50 20s
sh load/run.sh members 50 20s
npx lighthouse@13.9.1 http://localhost:3000/ --view
supabase db reset                                                                      # removes the invented data
```
