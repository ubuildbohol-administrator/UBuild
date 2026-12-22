#!/bin/sh
# Runs cargo in a container connected to the local Supabase stack, for machines without Rust.
#   scripts/cargo.sh test        scripts/cargo.sh clippy --all-targets        scripts/cargo.sh run   (API on :8080)
# Needs `supabase start` and `docker build -t ubuild-rust -f backend/Dockerfile.dev backend` first.
set -e
cd "$(dirname "$0")/.."
eval "$(supabase status -o env 2>/dev/null | grep -E '^(JWT_SECRET|PUBLISHABLE_KEY|SECRET_KEY)=')"
case "$*" in *openapi) ;; run*) ports="-p 8080:8080 --name ubuild_api" ;; esac
export MSYS_NO_PATHCONV=1
exec docker run --rm --init --network supabase_network_ubuild $ports -v "$(pwd -W 2>/dev/null || pwd)/backend:/work" -w /work \
  -v ubuild_cargo:/usr/local/cargo/registry -v ubuild_target:/target -e CARGO_TARGET_DIR=/target -e CARGO_BUILD_JOBS="${JOBS:-6}" \
  -e DATABASE_URL=postgres://ubuild_api:ubuild_api_dev@supabase_db_ubuild:5432/postgres \
  -e TEST_OWNER_URL=postgres://postgres:postgres@supabase_db_ubuild:5432/postgres \
  -e SUPABASE_URL=http://supabase_kong_ubuild:8000 -e SUPABASE_JWT_ISSUER=http://127.0.0.1:54321/auth/v1 \
  -e SUPABASE_JWT_SECRET="$JWT_SECRET" -e SUPABASE_PUBLISHABLE_KEY="$PUBLISHABLE_KEY" -e SUPABASE_SECRET_KEY="$SECRET_KEY" \
  -e ALLOWED_ORIGINS=http://localhost:5180,http://localhost:3000 -e PROXY_SECRET=local-development-proxy-secret-32-chars \
  -e VIEW_HASH_SECRET=local-development-view-secret-32-chars \
  ubuild-rust cargo "$@"
