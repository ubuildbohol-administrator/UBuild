-- Ratings from suspended accounts stop counting until the account is reinstated, as votes already do.
alter table public.reviews add column suspended boolean not null default false;

create or replace function app.review_guard() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if tg_op = 'UPDATE' and old.hidden_at is null and new.hidden_at is not null then return new; end if; -- moderation
  if tg_op = 'UPDATE' and old.suspended <> new.suspended then return new; end if; -- the reviewer's account was suspended or reinstated
  perform app.require_participant();
  if tg_op = 'UPDATE' and old.hidden_at is not null then perform app.fail(403, 'review_removed'); end if;
  if not app.is_published(new.project_id) then perform app.fail(404, 'project_not_found'); end if;
  if app.is_member(new.project_id, new.reviewer_id) then perform app.fail(403, 'own_project'); end if;
  new.updated_at := now(); return new;
end $$;

create or replace function app.review_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := coalesce(new.project_id, old.project_id); n int := 0; r int := 0;
begin
  if tg_op <> 'INSERT' and old.hidden_at is null and not old.suspended then n := n - 1; r := r - old.rating; end if;
  if tg_op <> 'DELETE' and new.hidden_at is null and not new.suspended then n := n + 1; r := r + new.rating; end if;
  update projects set review_count = review_count + n, rating_sum = rating_sum + r where id = v and (n <> 0 or r <> 0);
  if tg_op = 'INSERT' then
    perform app.notify(m.user_id, 'review', v, jsonb_build_object('title', pv.title, 'rating', new.rating)) from project_members m
      join projects p on p.id = m.project_id join project_versions pv on pv.id = p.published_version_id where m.project_id = v and m.status = 'accepted';
  end if;
  return null;
end $$;

create or replace function app.set_suspended(p_user uuid, p_suspended boolean, p_reason text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator');
begin
  if v = p_user then perform app.fail(403, 'self_action'); end if;
  if p_suspended and coalesce(btrim(p_reason), '') = '' then perform app.fail(422, 'reason_required'); end if;
  update profiles set suspended_at = case when p_suspended then now() end where id = p_user;
  if not found then perform app.fail(404, 'user_not_found'); end if;
  update private_user_details set suspension_reason = case when p_suspended then p_reason end where user_id = p_user;
  update votes set suspended = p_suspended where user_id = p_user and suspended <> p_suspended;
  update reviews set suspended = p_suspended where reviewer_id = p_user and suspended <> p_suspended;
  perform app.audit(case when p_suspended then 'user.suspended' else 'user.reinstated' end, 'user', p_user::text, jsonb_build_object('reason', p_reason));
end $$;

-- Accounts that are suspended already. The trigger above takes their stars out of the totals.
update public.reviews r set suspended = true from public.profiles p where p.id = r.reviewer_id and p.suspended_at is not null;
