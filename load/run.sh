#!/bin/sh
# Runs one k6 scenario against the release image: load/run.sh public|members VUS TIME
set -e
cd "$(dirname "$0")"
export MSYS_NO_PATHCONV=1
ids=$(docker exec supabase_db_ubuild psql -U postgres -Atc "select string_agg(id::text, ',') from (select id from projects where slug like 'load-%' order by vote_count desc limit 60) x")
exec docker run --rm --network supabase_network_ubuild -v "$(pwd -W 2>/dev/null || pwd):/load:ro" -e ONLY="$1" -e VUS="${2:-50}" -e TIME="${3:-20s}" -e IDS="$ids" \
  -e PROXY_SECRET=local-development-proxy-secret-32-chars grafana/k6 run --quiet --no-color /load/api.js
