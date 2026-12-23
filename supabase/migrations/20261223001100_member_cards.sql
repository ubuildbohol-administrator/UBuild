-- The virtual ID: a number in order of registration, and a code for its QR link. The number is easy to guess, so it never leads to anybody.
alter table public.profiles add column member_no int unique, add column card_code text not null unique default substr(replace(gen_random_uuid()::text, '-', ''), 1, 12);
update public.profiles p set member_no = n.no from (select id, row_number() over (order by created_at, id) as no from public.profiles) n where n.id = p.id;
create sequence public.member_no owned by public.profiles.member_no;
revoke all on sequence public.member_no from anon, authenticated;
select setval('public.member_no', coalesce(max(member_no), 0) + 1, false) from public.profiles;
alter table public.profiles alter column member_no set default nextval('public.member_no'), alter column member_no set not null;

-- Printed cards. Money changes hands in person when the card is handed over, so the site only keeps track of the request.
create table public.card_requests (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles (id) on delete cascade,
  state text not null default 'requested' check (state in ('requested', 'ready', 'handed_over', 'cancelled')),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create unique index card_requests_one_open on public.card_requests (user_id) where state in ('requested', 'ready');
create index card_requests_state_idx on public.card_requests (state, created_at);
create trigger touch before update on public.card_requests for each row execute function app.touch();
alter table public.card_requests enable row level security;
revoke all on public.card_requests from anon, authenticated;
grant select on public.card_requests to ubuild_api;
create policy read_cards on public.card_requests for select to ubuild_api using (user_id = (select app.uid()) or (select app.is_admin()));

alter table public.notifications drop constraint notifications_kind_check;
alter table public.notifications add constraint notifications_kind_check check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
  'invitation', 'invitation_accepted', 'leaderboard', 'verification', 'submission', 'badge', 'card_request', 'card_ready'));

create function app.request_card() returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_participant();
begin
  insert into card_requests (user_id) values (v) on conflict do nothing;
  if not found then return; end if; -- asked twice, one card
  -- Asked again after a cancellation: the new notice replaces the unread one.
  delete from notifications where actor_id = v and kind = 'card_request' and read_at is null;
  perform app.notify(r.user_id, 'card_request', null) from user_roles r where app.role_of(r.user_id) = 'administrator';
end $$;

-- Once the card is printed only an administrator can still cancel it.
create function app.cancel_card() returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  update card_requests set state = 'cancelled' where user_id = app.require_user() and state = 'requested';
  if not found then perform app.fail(409, 'card_not_cancellable'); end if;
end $$;

create function app.set_card(p_id uuid, p_state text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid;
begin
  perform app.require_role('administrator');
  update card_requests set state = p_state where id = p_id
    and ((state = 'requested' and p_state in ('ready', 'cancelled')) or (state = 'ready' and p_state in ('handed_over', 'cancelled'))) returning user_id into v;
  if v is null then perform app.fail(409, 'card_state'); end if;
  perform app.audit('card.' || p_state, 'user', v::text);
  if p_state = 'ready' then perform app.notify(v, 'card_ready', null); end if;
end $$;

revoke execute on function app.request_card, app.cancel_card, app.set_card from public;
grant execute on function app.request_card, app.cancel_card, app.set_card to ubuild_api;
