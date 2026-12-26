-- Making a reported project private must not be a way around the moderators.
create or replace function app.set_archived(p_project uuid, p_archived boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare p projects; v_to text;
begin
  perform app.require_user();
  if not app.owns(p_project) and not app.is_staff() then perform app.fail(403, 'owner_only'); end if;
  select * into p from projects where id = p_project for update;
  if p.id is null then perform app.fail(404, 'project_not_found'); end if;
  if p_archived = (p.state = 'archived') then
    -- A takedown counts even when the owner hid the project first: the check below goes by the latest record.
    if p_archived and not app.owns(p_project) then perform app.audit('project.archived', 'project', p.id::text); end if;
    return;
  end if;
  if not p_archived and not app.is_staff() then
    -- An owner cannot undo an archive a moderator imposed.
    if (select actor_id from audit_logs where action = 'project.archived'
        and target_id = p.id::text order by id desc limit 1) is distinct from p.owner_id then
      perform app.fail(403, 'archived_by_moderator');
    end if;
    if exists (select from reports where target_type = 'project' and target_id = p.id and status = 'open') then
      perform app.fail(409, 'report_open');
    end if;
  end if;
  v_to := case when p_archived then 'archived' when p.published_version_id is not null then 'published' else 'draft' end;
  if p_archived then
    update project_versions set state = 'draft', submitted_at = null where project_id = p.id and state = 'pending';
    update featured_projects set ended_at = now() where project_id = p.id and ended_at is null;
  end if;
  update projects set state = v_to, updated_at = now() where id = p.id;
  perform app.audit(case when p_archived then 'project.archived' else 'project.restored' end, 'project', p.id::text);
end $$;
