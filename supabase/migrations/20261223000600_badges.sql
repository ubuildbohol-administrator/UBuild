-- Badges on profiles. All but Founder are worked out from what people did, so nobody has to hand them out or take them back.
alter table public.profiles add column is_founder boolean not null default false;

create function app.set_founder(p_user uuid, p_founder boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_role('administrator');
  update profiles set is_founder = p_founder where id = p_user;
  if not found then perform app.fail(404, 'user_not_found'); end if;
  perform app.audit(case when p_founder then 'user.founder_given' else 'user.founder_taken' end, 'user', p_user::text);
end $$;

create or replace function app.reveal_identity(p_user uuid) returns jsonb language plpgsql security definer set search_path = public, app, pg_temp as $$
declare r jsonb;
begin
  perform app.require_role('administrator');
  select jsonb_build_object('person', app.person(p.id), 'first_name', p.first_name, 'middle_name', d.middle_name, 'surname', p.surname, 'birthdate', d.birthdate,
    'phone', d.phone, 'student_id', d.student_id, 'email', u.email, 'email_confirmed', u.email_confirmed_at is not null, 'verification_status', p.verification_status,
    'verification_note', d.verification_note, 'suspended', p.suspended_at is not null, 'suspension_reason', d.suspension_reason, 'role', app.role_of(p.id), 'founder', p.is_founder, 'created_at', p.created_at)
  into r from profiles p join private_user_details d on d.user_id = p.id join auth.users u on u.id = p.id where p.id = p_user;
  if r is null then perform app.fail(404, 'user_not_found'); end if;
  perform app.audit('identity.viewed', 'user', p_user::text);
  return r;
end $$;

-- Most important first. Only public activity counts: votes and stars without words stay private, so they earn nothing here.
-- shortcut: ranks everybody again for each person shown; store the results once there are thousands of projects.
create function app.badges(p_user uuid) returns text[] language sql stable as $$
  select array_remove(array[
    case when u.is_founder then 'founder' end,
    case when u.show_achievements and exists (select from public.weekly_leaderboard_results r join public.projects p on p.id = r.project_id and p.state = 'published'
        join public.project_members m on m.project_id = p.id and m.status = 'accepted' where r.rank = 1 and m.user_id = u.id) then 'weekly_winner' end,
    -- The three people on the most published projects, two or more.
    case when u.id in (select m.user_id from public.project_members m join public.projects p on p.id = m.project_id and p.state = 'published'
        join public.profiles x on x.id = m.user_id and x.is_public and x.verification_status = 'verified' and x.suspended_at is null
        where m.status = 'accepted' group by m.user_id having count(*) >= 2 order by count(*) desc, sum(p.vote_count) desc, m.user_id limit 3) then 'top_contributor' end,
    -- The three people who commented on or reviewed the most projects of others in 30 days, three or more.
    case when u.id in (select a.who from (
          select c.author_id as who, c.project_id from public.comments c where c.deleted_at is null and c.created_at > now() - interval '30 days'
          union select r.reviewer_id, r.project_id from public.reviews r where r.hidden_at is null and r.body <> '' and r.created_at > now() - interval '30 days') a
        join public.projects p on p.id = a.project_id and p.state = 'published'
        join public.profiles x on x.id = a.who and x.is_public and x.verification_status = 'verified' and x.suspended_at is null
        where not exists (select from public.project_members m where m.project_id = p.id and m.user_id = a.who and m.status = 'accepted')
        group by a.who having count(*) >= 3 order by count(*) desc, a.who limit 3) then 'top_fan' end,
    case when exists (select from public.project_members m join public.projects p on p.id = m.project_id and p.state = 'published'
        where m.user_id = u.id and m.status = 'accepted') then 'creator' end,
    case when (select count(*) from public.profiles x where x.created_at < u.created_at) < 100 then 'early_member' end
  ], null)
  from public.profiles u where u.id = p_user and u.is_public and u.verification_status = 'verified' and u.suspended_at is null $$;

revoke execute on function app.set_founder, app.badges from public;
grant execute on function app.set_founder, app.badges to ubuild_api;
