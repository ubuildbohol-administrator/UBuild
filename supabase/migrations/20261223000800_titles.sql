-- A title for people who run UBuild, such as "CEO of UBuild". Public pages show it in place of Student or Alumni.
-- Set only by the database owner: the API's role has no update grant on this column.
alter table public.profiles add column title text check (char_length(btrim(title)) between 1 and 40);

create or replace function app.person(p_user uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'handle', p.handle, 'name', p.full_name, 'avatar', left(md5(p.avatar_path), 8),
    'affiliation', coalesce(p.title, p.affiliation), 'verified', p.verification_status = 'verified', 'department', app.department_json(d))
  from public.profiles p join public.departments d on d.id = p.department_id where p.id = p_user $$;

-- As before, with the Administrator badge after Founder.
-- Most important first. Only public activity counts: votes and stars without words stay private, so they earn nothing here.
-- shortcut: ranks everybody again for each person shown; store the results once there are thousands of projects.
create or replace function app.badges(p_user uuid) returns text[] language sql stable as $$
  select array_remove(array[
    case when u.is_founder then 'founder' end,
    case when app.role_of(u.id) = 'administrator' then 'admin' end,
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
