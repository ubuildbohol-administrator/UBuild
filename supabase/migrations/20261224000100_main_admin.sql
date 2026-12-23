-- Two kinds of administrator. The main one (the single account marked is_ceo) can do everything; the others
-- do the daily work: verifying and suspending members, projects, reports, reviews, the blog and cards.
create function app.is_owner() returns boolean language sql stable security definer set search_path = public, app, pg_temp as $$
  select app.role_of(app.uid()) = 'administrator' and exists (select from profiles where id = app.uid() and is_ceo) $$;

create or replace function app.require_role(p_min text) returns uuid language plpgsql stable security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user();
begin
  if (p_min <> 'moderator' and not app.is_admin()) or not app.is_staff() then perform app.fail(403, 'forbidden'); end if;
  if p_min = 'owner' and not app.is_owner() then perform app.fail(403, 'main_admin_only'); end if;
  return v;
end $$;

-- The accounts of the team belong to the main administrator. The role row counts even while its holder is suspended.
create function app.require_over(p_user uuid) returns void language plpgsql stable security definer set search_path = public, app, pg_temp as $$
begin
  if p_user is distinct from app.uid() and not app.is_owner() and exists (select from user_roles where user_id = p_user) then
    perform app.fail(403, 'main_admin_only');
  end if;
end $$;
revoke execute on function app.is_owner, app.require_over from public;
grant execute on function app.is_owner, app.require_over to ubuild_api;

-- Only the check changes in these six, so it is replaced in place instead of repeating their bodies.
do $do$
declare f record; v_old text := 'app.require_role(''administrator'')'; v_sql text; n int := 0;
begin
  for f in select p.oid, p.proname from pg_proc p where p.pronamespace = 'app'::regnamespace
      and p.proname in ('set_role', 'prepare_deletion', 'set_founder', 'set_theme', 'verify_user', 'set_suspended') loop
    v_sql := pg_get_functiondef(f.oid);
    if f.proname in ('verify_user', 'set_suspended') then
      v_sql := regexp_replace(v_sql, '(app\.require_role\(''administrator''\);\s*begin)', E'\\1\n  perform app.require_over(p_user);');
      if position('app.require_over(p_user)' in v_sql) = 0 then raise exception 'could not limit %', f.proname; end if;
    else
      if position(v_old in v_sql) = 0 then raise exception 'could not limit %', f.proname; end if;
      v_sql := replace(v_sql, v_old, 'app.require_role(''owner'')');
    end if;
    execute v_sql;
    n := n + 1;
  end loop;
  if n <> 6 then raise exception 'expected six functions, found %', n; end if;
end $do$;

alter policy admin_insert on public.departments with check (app.is_owner());
alter policy admin_update on public.departments using (app.is_owner()) with check (app.is_owner());
alter policy admin_insert on public.categories with check (app.is_owner());
alter policy admin_update on public.categories using (app.is_owner()) with check (app.is_owner());
alter policy admin_insert on public.tags with check (app.is_owner());
alter policy admin_update on public.tags using (app.is_owner()) with check (app.is_owner());
alter policy read_admin on public.audit_logs using ((select app.is_owner()));

-- Tells the administrators when someone is ready to be verified: once the email is confirmed, because
-- nobody can be verified before that, and again when changed details need a second look.
alter table public.notifications drop constraint notifications_kind_check;
alter table public.notifications add constraint notifications_kind_check check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
  'invitation', 'invitation_accepted', 'leaderboard', 'verification', 'submission', 'badge', 'card_request', 'card_ready', 'signup'));

create function app.tell_signup(p_user uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if not exists (select from profiles p join auth.users u on u.id = p.id
      where p.id = p_user and p.verification_status = 'pending' and u.email_confirmed_at is not null) then return; end if;
  delete from notifications where kind = 'signup' and actor_id = p_user and read_at is null;
  insert into notifications (user_id, kind, actor_id)
    select r.user_id, 'signup', p_user from user_roles r
    where r.user_id <> p_user and app.role_of(r.user_id) = 'administrator'
      and not exists (select from notification_mutes m where m.user_id = r.user_id and m.kind = 'signup');
end $$;

create function app.signup_ready() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  begin perform app.tell_signup(new.id);
  exception when others then null; -- a notice must never stop someone from confirming an email or saving details
  end;
  return null;
end $$;
revoke execute on function app.tell_signup, app.signup_ready from public;

create trigger signup_confirmed after update of email_confirmed_at on auth.users for each row
  when (old.email_confirmed_at is null and new.email_confirmed_at is not null) execute function app.signup_ready();
create trigger signup_joined after insert on public.profiles for each row execute function app.signup_ready();
create trigger signup_again after update of verification_status on public.profiles for each row
  when (new.verification_status = 'pending' and old.verification_status <> 'pending') execute function app.signup_ready();

-- People who are already waiting get their notice now.
select app.tell_signup(id) from public.profiles where verification_status = 'pending';
