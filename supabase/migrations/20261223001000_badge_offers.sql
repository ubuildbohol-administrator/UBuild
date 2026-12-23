-- The check mark becomes something a person accepts, separate from the confirmed affiliation that voting and publishing need.
-- The first 20 members are invited to a badge of their own, and claim it for good once they are on a published project.
create table public.badge_offers (
  user_id uuid primary key references public.profiles (id) on delete cascade,
  offered_at timestamptz not null default now(),
  emailed_at timestamptz,
  -- When they were told that they can claim it.
  ready_at timestamptz,
  accepted_at timestamptz
);
alter table public.badge_offers enable row level security;
revoke all on public.badge_offers from anon, authenticated;
grant select on public.badge_offers to ubuild_api;
create policy read_offers on public.badge_offers for select to ubuild_api using (accepted_at is not null or user_id = (select app.uid()));

alter table public.notifications drop constraint notifications_kind_check;
alter table public.notifications add constraint notifications_kind_check check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
  'invitation', 'invitation_accepted', 'leaderboard', 'verification', 'submission', 'badge'));

-- People with a title run UBuild and carry the mark without an invitation. Nobody shows it before their affiliation is confirmed.
create or replace function app.person(p_user uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'handle', p.handle, 'name', p.full_name, 'avatar', left(md5(p.avatar_path), 8),
    'affiliation', coalesce(p.title, p.affiliation),
    'verified', p.verification_status = 'verified' and (p.title is not null or o.accepted_at is not null),
    'pioneer', p.verification_status = 'verified' and o.accepted_at is not null,
    'department', app.department_json(d))
  from public.profiles p join public.departments d on d.id = p.department_id left join public.badge_offers o on o.user_id = p.id where p.id = p_user $$;

create function app.on_published_project(p_user uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as $$
  select exists (select from project_members m join projects p on p.id = m.project_id and p.state = 'published' where m.user_id = p_user and m.status = 'accepted') $$;

-- Invites whoever is next in line, by registration, until 20 people have an invitation.
create function app.offer_badges() returns int language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid; n int := 0;
begin
  perform pg_advisory_xact_lock(hashtext('badge_offers')); -- two servers must not both give out the last places
  for v in insert into badge_offers (user_id, ready_at)
      select p.id, case when app.on_published_project(p.id) then now() end from profiles p join auth.users u on u.id = p.id
      where u.email_confirmed_at is not null and p.title is null and p.suspended_at is null and not exists (select from badge_offers o where o.user_id = p.id)
      order by p.created_at, p.id limit greatest(0, 20 - (select count(*) from badge_offers)) returning user_id
  loop
    perform app.notify(v, 'badge', null, jsonb_build_object('approved', app.on_published_project(v)));
    n := n + 1;
  end loop;
  -- Invited earlier, and their first project is out now.
  for v in update badge_offers o set ready_at = now() where o.ready_at is null and o.accepted_at is null and app.on_published_project(o.user_id) returning o.user_id
  loop
    perform app.notify(v, 'badge', null, '{"approved": true}');
  end loop;
  return n;
end $$;

-- Takes the next invitation to email, marked as sent first so that two servers never write to the same person twice.
create function app.next_badge_email() returns table (user_id uuid, email text) language sql security definer set search_path = public, app, pg_temp as $$
  update badge_offers o set emailed_at = now() from auth.users u
  where u.id = o.user_id and o.user_id = (select x.user_id from badge_offers x where x.emailed_at is null and x.accepted_at is null
    order by x.offered_at, x.user_id limit 1 for update skip locked)
  returning o.user_id, u.email::text $$;
create function app.badge_email_failed(p_user uuid) returns void language sql security definer set search_path = public, app, pg_temp as $$
  update badge_offers set emailed_at = null where user_id = p_user $$;

create function app.accept_badge() returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if not exists (select from badge_offers where user_id = app.uid()) then perform app.fail(404, 'no_badge_offer'); end if;
  if not app.on_published_project(app.uid()) then perform app.fail(409, 'badge_needs_project'); end if;
  update badge_offers set accepted_at = coalesce(accepted_at, now()) where user_id = app.uid();
end $$;

revoke execute on function app.on_published_project, app.offer_badges, app.next_badge_email, app.badge_email_failed, app.accept_badge from public;
grant execute on function app.on_published_project, app.offer_badges, app.next_badge_email, app.badge_email_failed, app.accept_badge to ubuild_api;
