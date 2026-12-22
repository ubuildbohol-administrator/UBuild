#!/bin/sh
# Writes .env for docker compose and frontend/.env for `npm run dev`, from the running local Supabase stack.
# Local development only: the values work nowhere else.
set -e
cd "$(dirname "$0")/.."
eval "$(supabase status -o env 2>/dev/null | grep -E '^(JWT_SECRET|PUBLISHABLE_KEY|SECRET_KEY)=')"
[ -n "$PUBLISHABLE_KEY" ] || { echo "Run 'supabase start' first." >&2; exit 1; }
proxy=local-development-proxy-secret-32-chars
cat > .env <<EOF
DATABASE_URL=postgres://ubuild_api:ubuild_api_dev@supabase_db_ubuild:5432/postgres
SUPABASE_PUBLISHABLE_KEY=$PUBLISHABLE_KEY
SUPABASE_SECRET_KEY=$SECRET_KEY
SUPABASE_JWT_SECRET=$JWT_SECRET
PUBLIC_SUPABASE_PUBLISHABLE_KEY=$PUBLISHABLE_KEY
PROXY_SECRET=$proxy
VIEW_HASH_SECRET=local-development-view-secret-32-chars
EOF
cat > frontend/.env <<EOF
API_URL=http://127.0.0.1:8080
PROXY_SECRET=$proxy
SUPABASE_URL=http://127.0.0.1:54321
PUBLIC_API_URL=http://localhost:8080
PUBLIC_SUPABASE_URL=http://127.0.0.1:54321
PUBLIC_SUPABASE_PUBLISHABLE_KEY=$PUBLISHABLE_KEY
EOF
echo "Wrote .env and frontend/.env"
