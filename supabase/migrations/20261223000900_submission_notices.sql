-- Tells moderators and administrators when a project arrives for review.
alter table public.notifications drop constraint notifications_kind_check;
alter table public.notifications add constraint notifications_kind_check check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
  'invitation', 'invitation_accepted', 'leaderboard', 'verification', 'submission'));

create or replace function app.submit_project(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v project_versions; p projects;
begin
  perform app.require_participant();
  if not app.owns(p_project) then perform app.fail(403, 'owner_only'); end if;
  select * into p from projects where id = p_project for update;
  if p.state = 'archived' then perform app.fail(409, 'project_archived'); end if;
  select * into v from project_versions where project_id = p_project and state = 'draft';
  if v.id is null then perform app.fail(409, 'nothing_to_submit'); end if;
  if btrim(v.short_description) = '' or btrim(v.description_md) = '' or v.category_id is null or v.dev_status is null then
    perform app.fail(422, 'incomplete_project');
  end if;
  update project_versions set state = 'pending', submitted_at = now(), rejection_reason = null where id = v.id;
  if p.state <> 'published' then update projects set state = 'pending_review' where id = p.id; end if;
  update projects set updated_at = now() where id = p.id;
  -- Sent again after a withdrawal: the new notice replaces the unread one.
  delete from notifications where project_id = p.id and kind = 'submission' and read_at is null;
  perform app.notify(r.user_id, 'submission', p.id, jsonb_build_object('title', v.title)) from user_roles r where app.role_of(r.user_id) <> 'member';
end $$;

-- Projects that are already waiting get their notice now.
insert into public.notifications (user_id, kind, project_id, actor_id, data, created_at)
  select r.user_id, 'submission', p.id, p.owner_id, jsonb_build_object('title', v.title), v.submitted_at
  from public.project_versions v join public.projects p on p.id = v.project_id cross join public.user_roles r
  where v.state = 'pending' and r.user_id <> p.owner_id and app.role_of(r.user_id) <> 'member';
