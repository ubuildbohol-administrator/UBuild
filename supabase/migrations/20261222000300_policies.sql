-- Row Level Security. Supabase's browser-facing roles get no table access at all;
-- the API role gets narrow column grants, and policies decide the rows.

-- Search and filters. Runs as owner for speed, so it filters on state itself and returns only ids.
create function app.discover(p_q text, p_department text, p_category text, p_status text, p_type text, p_tags text[], p_sort text, p_limit int, p_offset int)
returns table (project_id uuid, total bigint) language plpgsql stable security definer set search_path = public, app, pg_temp as $fn$
declare v_order text := case p_sort
  when 'trending' then 'coalesce(w.votes, 0) desc, p.vote_count desc, p.published_at desc'
  when 'votes' then 'p.vote_count desc, p.published_at'
  when 'rating' then 'case when p.review_count > 0 then p.rating_sum::numeric / p.review_count end desc nulls last, p.review_count desc'
  when 'oldest' then 'p.published_at'
  when 'relevance' then 'ts_rank(p.search, websearch_to_tsquery(''english'', $1)) desc nulls last'
  else 'p.published_at desc' end;
begin
  return query execute 'select p.id, count(*) over () from projects p join project_versions v on v.id = p.published_version_id '
    || case when p_sort = 'trending' then 'left join (select x.project_id, count(*) as votes from votes x where x.active and not x.suspended
         and x.counted_at >= app.period_start(''week'') group by 1) w on w.project_id = p.id ' else '' end
    || 'where p.state = ''published'''
    || case when p_q is not null then ' and (p.search @@ websearch_to_tsquery(''english'', $1) or p.search @@ websearch_to_tsquery(''simple'', $1) or v.title ilike ''%'' || $9 || ''%'')' else '' end
    || case when p_department is not null then ' and exists (select from project_departments pd join departments d on d.id = pd.department_id where pd.project_id = p.id and d.slug = $2)' else '' end
    || case when p_category is not null then ' and v.category_id = (select id from categories where slug = $3)' else '' end
    || case when p_status is not null then ' and v.dev_status = $4' else '' end
    || case when p_type is not null then ' and v.project_type = $5' else '' end
    || case when cardinality(p_tags) > 0 then ' and (select count(*) from project_tags pt join tags t on t.id = pt.tag_id where pt.version_id = v.id and t.slug = any($6)) = cardinality($6)' else '' end
    || ' order by ' || v_order || ', p.id limit $7 offset $8'
  using p_q, p_department, p_category, p_status, p_type, p_tags, p_limit, p_offset, replace(replace(replace(p_q, '\', '\\'), '%', '\%'), '_', '\_');
end $fn$;

-- An invitee cannot see the draft itself, only what they were invited to.
create function app.my_invitations() returns setof jsonb language sql stable security definer set search_path = public, app, pg_temp as $$
  select jsonb_build_object('id', m.id, 'project_id', m.project_id, 'title', (select title from project_versions v where v.project_id = m.project_id order by version_no desc limit 1),
    'role_title', m.role_title, 'can_edit', m.can_edit, 'invited_by', app.person(m.invited_by), 'created_at', m.created_at)
  from project_members m where m.user_id = app.uid() and m.status = 'invited' order by m.created_at desc $$;

-- The only way staff read registration details; every look is logged.
create function app.reveal_identity(p_user uuid) returns jsonb language plpgsql security definer set search_path = public, app, pg_temp as $$
declare r jsonb;
begin
  perform app.require_role('administrator');
  select jsonb_build_object('person', app.person(p.id), 'first_name', p.first_name, 'middle_name', d.middle_name, 'surname', p.surname, 'birthdate', d.birthdate,
    'phone', d.phone, 'student_id', d.student_id, 'email', u.email, 'email_confirmed', u.email_confirmed_at is not null, 'verification_status', p.verification_status,
    'verification_note', d.verification_note, 'suspended', p.suspended_at is not null, 'suspension_reason', d.suspension_reason, 'role', app.role_of(p.id), 'created_at', p.created_at)
  into r from profiles p join private_user_details d on d.user_id = p.id join auth.users u on u.id = p.id where p.id = p_user;
  if r is null then perform app.fail(404, 'user_not_found'); end if;
  perform app.audit('identity.viewed', 'user', p_user::text);
  return r;
end $$;

------------------------------------------------------------------ grants
revoke all on all tables in schema public from anon, authenticated;
revoke all on all sequences in schema public from anon, authenticated;
alter default privileges in schema public revoke all on tables from anon, authenticated;
alter default privileges in schema public revoke all on sequences from anon, authenticated;
alter default privileges in schema public revoke all on functions from anon, authenticated;

revoke execute on all functions in schema app from public;
grant usage on schema app, public to ubuild_api;
grant execute on all functions in schema app to ubuild_api;
revoke execute on function app.audit, app.notify, app.bootstrap_admin, app.sync_departments, app.refresh_search from ubuild_api;

grant select on all tables in schema public to ubuild_api;
revoke select on public.vote_events, public.project_views from ubuild_api;
grant insert, update on public.departments, public.categories, public.tags to ubuild_api;
grant update (bio, github_url, linkedin_url, portfolio_url, is_public, show_achievements, avatar_path) on public.profiles to ubuild_api;
grant delete on public.deletion_requests, public.project_images, public.comment_votes, public.reviews, public.bookmarks, public.notification_mutes, public.storage_garbage to ubuild_api;
grant update (title, short_description, description_md, primary_department_id, category_id, dev_status, project_type, started_on, completed_on,
  academic_year, website_url, github_url, docs_url, download_url, other_url, youtube_id) on public.project_versions to ubuild_api;
grant insert (id, version_id, storage_path, width, height, caption, alt_text, position, is_cover) on public.project_images to ubuild_api;
grant update (storage_path, width, height, caption, alt_text, position, is_cover) on public.project_images to ubuild_api;
grant insert (project_id, author_id, parent_id, body) on public.comments to ubuild_api;
grant update (body, edited_at, deleted_at) on public.comments to ubuild_api;
grant insert (comment_id, user_id) on public.comment_votes to ubuild_api;
grant insert (project_id, reviewer_id, rating, body) on public.reviews to ubuild_api;
grant update (rating, body) on public.reviews to ubuild_api;
grant insert (user_id, project_id) on public.bookmarks to ubuild_api;
grant update (read_at) on public.notifications to ubuild_api;
grant insert on public.notification_mutes to ubuild_api;

------------------------------------------------------------------ policies
do $$ declare t text; begin
  for t in select tablename from pg_tables where schemaname = 'public' loop execute format('alter table public.%I enable row level security', t); end loop;
  -- readable by everyone (public facts)
  foreach t in array array['departments', 'categories', 'tags', 'profiles', 'weekly_leaderboards', 'weekly_leaderboard_results', 'featured_projects', 'storage_garbage'] loop
    execute format('create policy read_all on public.%I for select to ubuild_api using (true)', t); end loop;
  -- taxonomy is managed by administrators
  foreach t in array array['departments', 'categories', 'tags'] loop
    execute format('create policy admin_insert on public.%I for insert to ubuild_api with check (app.is_admin())', t);
    execute format('create policy admin_update on public.%I for update to ubuild_api using (app.is_admin()) with check (app.is_admin())', t); end loop;
end $$;

create policy edit_own on public.profiles for update to ubuild_api using (id = (select app.uid())) with check (id = (select app.uid()));
create policy read_own on public.private_user_details for select to ubuild_api using (user_id = (select app.uid()));
create policy read_roles on public.user_roles for select to ubuild_api using (user_id = (select app.uid()) or (select app.is_admin()));
create policy read_requests on public.deletion_requests for select to ubuild_api using (user_id = (select app.uid()) or (select app.is_admin()));
create policy cancel_own on public.deletion_requests for delete to ubuild_api using (user_id = (select app.uid()));

create policy read_projects on public.projects for select to ubuild_api
  using (state = 'published' or (select app.is_staff()) or app.is_member(id, (select app.uid())));
create policy read_versions on public.project_versions for select to ubuild_api
  using ((state = 'approved' and exists (select from public.projects p where p.id = project_id and p.state = 'published'))
    or (select app.is_staff()) or app.is_member(project_id, (select app.uid())));
create policy edit_draft on public.project_versions for update to ubuild_api
  using (state = 'draft' and app.can_edit(project_id)) with check (state = 'draft' and app.can_edit(project_id));

create policy read_members on public.project_members for select to ubuild_api
  using (user_id = (select app.uid()) or (status = 'accepted' and exists (select from public.projects p where p.id = project_id))
    or (select app.is_staff()) or app.is_member(project_id, (select app.uid())));
create policy read_departments on public.project_departments for select to ubuild_api using (exists (select from public.projects p where p.id = project_id));

create policy read_images on public.project_images for select to ubuild_api using (app.can_see_version(version_id));
create policy add_images on public.project_images for insert to ubuild_api
  with check (exists (select from public.project_versions v where v.id = version_id and v.state = 'draft' and app.can_edit(v.project_id)));
create policy edit_images on public.project_images for update to ubuild_api
  using (exists (select from public.project_versions v where v.id = version_id and v.state = 'draft' and app.can_edit(v.project_id)));
create policy remove_images on public.project_images for delete to ubuild_api
  using (exists (select from public.project_versions v where v.id = version_id and v.state = 'draft' and app.can_edit(v.project_id)));
create policy read_tags on public.project_tags for select to ubuild_api using (app.can_see_version(version_id));
create policy purge_garbage on public.storage_garbage for delete to ubuild_api using (true);

create policy read_own on public.votes for select to ubuild_api using (user_id = (select app.uid()));

create policy read_comments on public.comments for select to ubuild_api using (exists (select from public.projects p where p.id = project_id));
create policy write_own on public.comments for insert to ubuild_api with check (author_id = (select app.uid()));
create policy edit_own on public.comments for update to ubuild_api using (author_id = (select app.uid()) and deleted_at is null) with check (author_id = (select app.uid()));
create policy read_own on public.comment_votes for select to ubuild_api using (user_id = (select app.uid()));
create policy write_own on public.comment_votes for insert to ubuild_api with check (user_id = (select app.uid()));
create policy remove_own on public.comment_votes for delete to ubuild_api using (user_id = (select app.uid()));

create policy read_reviews on public.reviews for select to ubuild_api
  using ((hidden_at is null and exists (select from public.projects p where p.id = project_id)) or reviewer_id = (select app.uid()) or (select app.is_staff()));
create policy write_own on public.reviews for insert to ubuild_api with check (reviewer_id = (select app.uid()));
create policy edit_own on public.reviews for update to ubuild_api using (reviewer_id = (select app.uid())) with check (reviewer_id = (select app.uid()));
create policy remove_own on public.reviews for delete to ubuild_api using (reviewer_id = (select app.uid()) and hidden_at is null);

create policy own on public.bookmarks for all to ubuild_api using (user_id = (select app.uid())) with check (user_id = (select app.uid()));
create policy own on public.notification_mutes for all to ubuild_api using (user_id = (select app.uid())) with check (user_id = (select app.uid()));
create policy read_own on public.notifications for select to ubuild_api using (user_id = (select app.uid()));
create policy mark_own on public.notifications for update to ubuild_api using (user_id = (select app.uid())) with check (user_id = (select app.uid()));

create policy read_staff on public.reports for select to ubuild_api using ((select app.is_staff()));
create policy read_admin on public.audit_logs for select to ubuild_api using ((select app.is_admin()));

-- Realtime: a signed-in browser may listen to its own topic and nothing else.
do $$ begin
  if to_regclass('realtime.messages') is not null then
    execute $p$create policy ubuild_own_topic on realtime.messages for select to authenticated
      using (realtime.topic() = 'user:' || (select auth.uid())::text and extension = 'broadcast')$p$;
  end if;
end $$;
