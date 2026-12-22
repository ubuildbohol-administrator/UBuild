-- Signed-in devices, and a code by email as a second step when signing in.

alter table public.profiles add column two_step boolean not null default false;
grant update (two_step) on public.profiles to ubuild_api;

-- Access tokens outlive their session by up to an hour, so every request asks whether the session still exists.
create function app.session_live(p_session uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as $$
  select exists (select from auth.sessions where id = p_session and user_id = app.uid()) $$;

create function app.my_sessions() returns table (id uuid, user_agent text, created_at timestamptz, last_used_at timestamptz)
  language sql stable security definer set search_path = public, app, pg_temp as $$
  select s.id, s.user_agent, s.created_at, greatest(s.created_at, s.refreshed_at at time zone 'utc') from auth.sessions s
  where s.user_id = app.uid() and (s.not_after is null or s.not_after > now()) order by 4 desc limit 20 $$;

/* Ends one session, or without p_id every session except p_keep. */
create function app.end_sessions(p_id uuid, p_keep uuid) returns void language sql security definer set search_path = public, app, pg_temp as $$
  delete from auth.sessions where user_id = app.uid() and case when p_id is null then id is distinct from p_keep else id = p_id end $$;

revoke execute on all functions in schema app from public;
grant execute on function app.session_live, app.my_sessions, app.end_sessions to ubuild_api;
