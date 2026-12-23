-- The Spotlight is one project a week, chosen by up to ten senators the main administrator appoints.
-- Votes given in one week decide who is on the billboard in the next. The leaderboard stays with everyone's upvotes.
create table public.senators (
  user_id uuid primary key references public.profiles (id) on delete cascade,
  created_at timestamptz not null default now()
);
create table public.spotlight_votes (
  week_start timestamptz not null,
  user_id uuid not null references public.profiles (id) on delete cascade,
  project_id uuid not null references public.projects (id) on delete cascade,
  voted_at timestamptz not null default now(),
  primary key (week_start, user_id)
);
create index spotlight_votes_project_idx on public.spotlight_votes (project_id);
-- Who holds a seat is public. Who voted for what is not: no role may read the votes, only the functions below do.
alter table public.senators enable row level security;
alter table public.spotlight_votes enable row level security;
revoke all on public.senators, public.spotlight_votes from anon, authenticated;
grant select on public.senators to ubuild_api;
create policy read_senators on public.senators for select to ubuild_api using (true);

alter table public.notifications drop constraint notifications_kind_check;
alter table public.notifications add constraint notifications_kind_check check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
  'invitation', 'invitation_accepted', 'leaderboard', 'verification', 'submission', 'badge', 'card_request', 'card_ready', 'signup', 'senator'));

create function app.set_senator(p_user uuid, p_on boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_role('owner');
  perform pg_advisory_xact_lock(hashtext('ubuild.senators')); -- two clicks at once must not make eleven
  if p_on then
    if exists (select from senators where user_id = p_user) then return; end if;
    if not app.can_participate(p_user) then perform app.fail(409, 'senator_not_verified'); end if;
    if (select count(*) from senators) >= 10 then perform app.fail(409, 'senate_full'); end if;
    insert into senators (user_id) values (p_user);
    perform app.notify(p_user, 'senator', null);
  else
    delete from senators where user_id = p_user;
    if not found then return; end if;
    delete from spotlight_votes where user_id = p_user and week_start = app.period_start('week');
    delete from notifications where user_id = p_user and kind = 'senator' and read_at is null;
  end if;
  perform app.audit(case when p_on then 'senator.appointed' else 'senator.removed' end, 'user', p_user::text);
end $$;

create function app.vote_spotlight(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_participant();
begin
  if not exists (select from senators where user_id = v) then perform app.fail(403, 'not_senator'); end if;
  if not app.is_published(p_project) then perform app.fail(404, 'project_not_found'); end if;
  if app.is_member(p_project, v) then perform app.fail(403, 'own_project'); end if;
  if not app.can_participate((select owner_id from projects where id = p_project)) then perform app.fail(409, 'owner_not_verified'); end if;
  insert into spotlight_votes (week_start, user_id, project_id) values (app.period_start('week'), v, p_project)
    on conflict (week_start, user_id) do update set project_id = excluded.project_id, voted_at = now() where spotlight_votes.project_id <> excluded.project_id;
end $$;

-- The project on the billboard: the winner of the latest finished week with votes. A tie goes to the project that reached
-- its votes first. Until the first vote there is the last project picked by hand.
create function app.spotlight(p_now timestamptz default now()) returns table (project_id uuid, since timestamptz, votes int)
language sql stable security definer set search_path = public, app, pg_temp as $$
  with standing as (
    select v.week_start, v.project_id, count(*)::int as votes, max(v.voted_at) as reached_at from spotlight_votes v
    join profiles s on s.id = v.user_id and s.suspended_at is null
    where v.week_start < app.period_start('week', p_now) group by 1, 2
    -- Far in the past, so any vote comes before them, the newest pick first.
    union all select f.created_at - interval '1000 years', f.project_id, 0, f.created_at from featured_projects f where f.ended_at is null)
  select t.project_id, case when t.votes > 0 then app.period_start('week', t.week_start + interval '8 days') end, t.votes
  from standing t join projects p on p.id = t.project_id and p.state = 'published'
  where app.can_participate(p.owner_id)
  order by t.week_start desc, t.votes desc, t.reached_at, t.project_id limit 1 $$;

-- What a senator sees while the vote is open. The count per project stays closed until the week ends.
create function app.senate() returns jsonb language plpgsql stable security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); v_week timestamptz := app.period_start('week'); v_seat boolean;
begin
  v_seat := exists (select from senators where user_id = v);
  if not v_seat and not app.is_owner() then perform app.fail(403, 'not_senator'); end if;
  return jsonb_build_object('seated', v_seat, 'closes_at', app.period_start('week', v_week + interval '8 days'),
    'senators', coalesce((select jsonb_agg(app.person(user_id) order by created_at, user_id) from senators), '[]'),
    'voted', (select count(*) from spotlight_votes where week_start = v_week),
    'choice', (select app.project_card(s.project_id) from spotlight_votes s where s.week_start = v_week and s.user_id = v));
end $$;

drop function app.set_featured(uuid, boolean); -- nobody picks by hand any more
revoke execute on function app.set_senator, app.vote_spotlight, app.spotlight, app.senate from public;
grant execute on function app.set_senator, app.vote_spotlight, app.spotlight, app.senate to ubuild_api;
