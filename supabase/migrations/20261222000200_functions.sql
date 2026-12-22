-- Transactional rules. Errors use SQLSTATE 'UB<http status>' and a stable code as the message,
-- which the API maps one-to-one onto its error responses.
create function app.fail(p_status int, p_code text) returns void language plpgsql stable as $$
begin raise exception using errcode = 'UB' || p_status, message = p_code; end $$;

------------------------------------------------------------------ identity
create function app.uid() returns uuid language sql stable as
$$ select nullif(current_setting('app.user_id', true), '')::uuid $$;

create function app.role_of(p_user uuid) returns text language sql stable security definer set search_path = public, app, pg_temp as
$$ select coalesce((select r.role from user_roles r join profiles p on p.id = r.user_id
     where r.user_id = p_user and p.suspended_at is null), 'member') $$;
create function app.is_staff() returns boolean language sql stable as
$$ select app.role_of(app.uid()) in ('moderator', 'administrator') $$;
create function app.is_admin() returns boolean language sql stable as
$$ select app.role_of(app.uid()) = 'administrator' $$;

create function app.can_participate(p_user uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from profiles where id = p_user and verification_status = 'verified' and suspended_at is null) $$;

create function app.is_member(p_project uuid, p_user uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from project_members where project_id = p_project and user_id = p_user and status = 'accepted') $$;
create function app.can_edit(p_project uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from project_members m join profiles p on p.id = m.user_id
     where m.project_id = p_project and m.user_id = app.uid() and m.status = 'accepted' and m.can_edit and p.suspended_at is null) $$;
create function app.owns(p_project uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from projects j join profiles p on p.id = j.owner_id
     where j.id = p_project and j.owner_id = app.uid() and p.suspended_at is null) $$;
create function app.is_published(p_project uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from projects where id = p_project and state = 'published') $$;
create function app.can_see_version(p_version uuid) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from project_versions v join projects p on p.id = v.project_id where v.id = p_version
     and ((p.state = 'published' and p.published_version_id = v.id) or app.is_member(p.id, app.uid()) or app.is_staff())) $$;

create function app.require_user() returns uuid language plpgsql stable security definer set search_path = public, app, pg_temp as $$
declare r profiles;
begin
  select * into r from profiles where id = app.uid();
  if r.id is null then perform app.fail(401, 'unauthenticated'); end if;
  if r.suspended_at is not null then perform app.fail(403, 'suspended'); end if;
  return r.id;
end $$;
create function app.require_participant() returns uuid language plpgsql stable security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user();
begin
  if not app.can_participate(v) then perform app.fail(403, 'not_verified'); end if;
  return v;
end $$;
create function app.require_role(p_min text) returns uuid language plpgsql stable security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user();
begin
  if (p_min = 'administrator' and not app.is_admin()) or not app.is_staff() then perform app.fail(403, 'forbidden'); end if;
  return v;
end $$;

------------------------------------------------------------------ helpers
create function app.slugify(p text) returns text language sql immutable as
$$ select coalesce(nullif(trim(both '-' from left(regexp_replace(lower(translate(p,
     'áàâäãåéèêëíìîïóòôöõúùûüñçÁÀÂÄÃÅÉÈÊËÍÌÎÏÓÒÔÖÕÚÙÛÜÑÇ', 'aaaaaaeeeeiiiiooooouuuuncaaaaaaeeeeiiiiooooouuuunc')),
     '[^a-z0-9]+', '-', 'g'), 60)), ''), 'x') $$;

create function app.audit(p_action text, p_type text, p_target text, p_meta jsonb default '{}') returns void
language sql security definer set search_path = public, app, pg_temp as
$$ insert into audit_logs (actor_id, action, target_type, target_id, meta) values (app.uid(), p_action, p_type, p_target, p_meta) $$;

create function app.notify(p_user uuid, p_kind text, p_project uuid, p_data jsonb default '{}') returns void
language sql security definer set search_path = public, app, pg_temp as
$$ insert into notifications (user_id, kind, project_id, actor_id, data)
   select p_user, p_kind, p_project, app.uid(), p_data
   where p_user is not null and p_user is distinct from app.uid()
     and not exists (select from notification_mutes where user_id = p_user and kind = p_kind) $$;

create function app.touch() returns trigger language plpgsql as $$ begin new.updated_at := now(); return new; end $$;
create trigger touch before update on public.profiles for each row execute function app.touch();
create trigger touch before update on public.private_user_details for each row execute function app.touch();
create trigger touch before update on public.project_versions for each row execute function app.touch();

------------------------------------------------------------------ accounts
create function app.student_id_taken(p text) returns boolean language sql stable security definer set search_path = public, app, pg_temp as
$$ select exists (select from private_user_details where student_id = p) $$;

create function app.create_account(p_user uuid, d jsonb) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  insert into profiles (id, handle, first_name, surname, department_id, affiliation)
  values (p_user, app.slugify((d->>'first_name') || ' ' || (d->>'surname')) || '-' || substr(replace(gen_random_uuid()::text, '-', ''), 1, 6),
    d->>'first_name', d->>'surname', (d->>'department_id')::uuid, d->>'affiliation');
  insert into private_user_details (user_id, middle_name, birthdate, phone, student_id)
  values (p_user, d->>'middle_name', (d->>'birthdate')::date, d->>'phone', d->>'student_id');
end $$;

-- Changing anything an administrator verified sends the account back to Pending.
create function app.update_identity(d jsonb) returns text language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); p profiles; q private_user_details; changed boolean;
begin
  select * into p from profiles where id = v for update;
  select * into q from private_user_details where user_id = v for update;
  changed := (p.first_name, p.surname, p.department_id, p.affiliation, q.middle_name, q.birthdate, q.student_id)
    is distinct from (d->>'first_name', d->>'surname', (d->>'department_id')::uuid, d->>'affiliation',
      d->>'middle_name', (d->>'birthdate')::date, d->>'student_id');
  update private_user_details set middle_name = d->>'middle_name', birthdate = (d->>'birthdate')::date,
    student_id = d->>'student_id', phone = d->>'phone' where user_id = v;
  if changed then
    update profiles set first_name = d->>'first_name', surname = d->>'surname', department_id = (d->>'department_id')::uuid,
      affiliation = d->>'affiliation', verification_status = 'pending', verified_at = null where id = v;
    perform app.audit('identity.changed', 'user', v::text);
  end if;
  return (select verification_status from profiles where id = v);
end $$;

create function app.request_deletion(p_reason text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.uid();
begin
  if v is null then perform app.fail(401, 'unauthenticated'); end if;
  insert into deletion_requests (user_id, reason) values (v, p_reason) on conflict (user_id) do nothing;
  perform app.audit('account.deletion_requested', 'user', v::text);
end $$;

------------------------------------------------------------------ project workflow
create function app.sync_departments(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_primary uuid;
begin
  select v.primary_department_id into v_primary from projects p
    join project_versions v on v.id = coalesce(p.published_version_id,
      (select id from project_versions where project_id = p.id order by version_no desc limit 1))
    where p.id = p_project;
  if v_primary is null then return; end if;
  delete from project_departments where project_id = p_project;
  insert into project_departments (project_id, department_id, is_primary)
  select p_project, d, d = v_primary from (
    select v_primary as d union
    select pr.department_id from project_members m join profiles pr on pr.id = m.user_id
      where m.project_id = p_project and m.status = 'accepted') s;
end $$;

create function app.members_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if coalesce(new.status, '') = 'accepted' or coalesce(old.status, '') = 'accepted' then
    perform app.sync_departments(coalesce(new.project_id, old.project_id));
  end if;
  return null;
end $$;
create trigger members_changed after insert or update of status or delete on public.project_members
  for each row execute function app.members_changed();

create function app.profile_department_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.sync_departments(project_id) from project_members where user_id = new.id and status = 'accepted';
  return null;
end $$;
create trigger profile_department_changed after update of department_id on public.profiles
  for each row when (old.department_id is distinct from new.department_id) execute function app.profile_department_changed();

create function app.create_project(p_title text) returns uuid language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); v_project uuid;
begin
  if (select count(*) from projects where owner_id = v and state = 'draft') >= 20 then perform app.fail(409, 'too_many_drafts'); end if;
  insert into projects (owner_id, slug) values (v, 'draft-' || replace(gen_random_uuid()::text, '-', '')) returning id into v_project;
  insert into project_versions (project_id, version_no, title, primary_department_id)
    values (v_project, 1, p_title, (select department_id from profiles where id = v));
  insert into project_members (project_id, user_id, role_title, status, can_edit, responded_at)
    values (v_project, v, 'Project Leader', 'accepted', true, now());
  return v_project;
end $$;

-- Returns an editable version: the current draft, a reopened rejection, or a clone of the published version.
create function app.open_draft(p_project uuid) returns uuid language plpgsql security definer set search_path = public, app, pg_temp as $$
declare p projects; v project_versions; v_new uuid;
begin
  perform app.require_user();
  if not app.can_edit(p_project) then perform app.fail(404, 'project_not_found'); end if;
  select * into p from projects where id = p_project for update;
  if p.state = 'archived' then perform app.fail(409, 'project_archived'); end if;
  select * into v from project_versions where project_id = p_project and state in ('draft', 'pending', 'rejected');
  if v.state = 'pending' then perform app.fail(409, 'under_review'); end if;
  if v.state = 'draft' then return v.id; end if;
  if v.state = 'rejected' then
    update project_versions set state = 'draft' where id = v.id;
    if p.state = 'rejected' then update projects set state = 'draft', updated_at = now() where id = p.id; end if;
    return v.id;
  end if;
  insert into project_versions (project_id, version_no, title, short_description, description_md, primary_department_id,
      category_id, dev_status, project_type, started_on, completed_on, academic_year, website_url, github_url, docs_url,
      download_url, other_url, youtube_id)
    select project_id, (select max(version_no) + 1 from project_versions where project_id = p.id), title, short_description,
      description_md, primary_department_id, category_id, dev_status, project_type, started_on, completed_on, academic_year,
      website_url, github_url, docs_url, download_url, other_url, youtube_id
    from project_versions where id = p.published_version_id returning id into v_new;
  insert into project_images (version_id, storage_path, width, height, caption, alt_text, position, is_cover)
    select v_new, storage_path, width, height, caption, alt_text, position, is_cover from project_images where version_id = p.published_version_id;
  insert into project_tags (version_id, tag_id) select v_new, tag_id from project_tags where version_id = p.published_version_id;
  return v_new;
end $$;

create function app.submit_project(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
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
end $$;

create function app.withdraw_submission(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_user();
  if not app.owns(p_project) then perform app.fail(403, 'owner_only'); end if;
  perform 1 from projects where id = p_project for update;
  update project_versions set state = 'draft', submitted_at = null where project_id = p_project and state = 'pending';
  if not found then perform app.fail(409, 'not_under_review'); end if;
  update projects set state = 'draft' where id = p_project and state = 'pending_review';
end $$;

create function app.refresh_search(p_project uuid) returns void language sql security definer set search_path = public, app, pg_temp as $$
  update projects p set search =
      setweight(to_tsvector('english', v.title), 'A')
      || setweight(to_tsvector('english', coalesce((select string_agg(t.name, ' ') from project_tags pt join tags t on t.id = pt.tag_id where pt.version_id = v.id), '')), 'A')
      || setweight(to_tsvector('english', v.short_description), 'B')
      || setweight(to_tsvector('simple', coalesce((select string_agg(pr.full_name, ' ') from project_members m join profiles pr on pr.id = m.user_id where m.project_id = p.id and m.status = 'accepted'), '')), 'C')
      || setweight(to_tsvector('english', v.description_md), 'D')
  from project_versions v where p.id = p_project and v.id = p.published_version_id
$$;

create function app.review_project(p_project uuid, p_approve boolean, p_reason text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_staff uuid := app.require_role('moderator'); p projects; v project_versions; v_slug text; v_base text; n int := 1;
begin
  select * into p from projects where id = p_project for update;
  select * into v from project_versions where project_id = p_project and state = 'pending' for update;
  if v.id is null then perform app.fail(409, 'not_under_review'); end if;
  if app.is_member(p_project, v_staff) then perform app.fail(403, 'own_project'); end if;
  if not p_approve then
    if coalesce(btrim(p_reason), '') = '' then perform app.fail(422, 'reason_required'); end if;
    update project_versions set state = 'rejected', rejection_reason = p_reason, reviewed_at = now(), reviewed_by = v_staff where id = v.id;
    if p.state = 'pending_review' then update projects set state = 'rejected', updated_at = now() where id = p.id; end if;
  else
    if not app.can_participate(p.owner_id) then perform app.fail(409, 'owner_not_verified'); end if;
    update project_versions set state = 'superseded' where id = p.published_version_id;
    update project_versions set state = 'approved', rejection_reason = null, reviewed_at = now(), reviewed_by = v_staff where id = v.id;
    v_slug := p.slug;
    if p.published_at is null then -- the public URL is fixed at first publication
      v_base := app.slugify(v.title); v_slug := v_base;
      while exists (select from projects where slug = v_slug) loop n := n + 1; v_slug := v_base || '-' || n; end loop;
    end if;
    update projects set state = 'published', published_version_id = v.id, published_at = coalesce(published_at, now()),
      slug = v_slug, updated_at = now() where id = p.id;
    perform app.sync_departments(p.id);
    perform app.refresh_search(p.id);
  end if;
  perform app.notify(m.user_id, case when p_approve then 'project_approved' else 'project_rejected' end, p.id,
      jsonb_build_object('title', v.title)) from project_members m where m.project_id = p.id and m.status = 'accepted' and m.can_edit;
  perform app.audit(case when p_approve then 'project.approved' else 'project.rejected' end, 'project', p.id::text,
    jsonb_build_object('title', v.title, 'version', v.version_no, 'reason', p_reason));
end $$;

-- Owners archive their own projects; staff may archive any (moderation).
create function app.set_archived(p_project uuid, p_archived boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare p projects; v_to text;
begin
  perform app.require_user();
  if not app.owns(p_project) and not app.is_staff() then perform app.fail(403, 'owner_only'); end if;
  select * into p from projects where id = p_project for update;
  if p.id is null then perform app.fail(404, 'project_not_found'); end if;
  if p_archived = (p.state = 'archived') then return; end if;
  -- An owner cannot undo an archive a moderator imposed.
  if not p_archived and not app.is_staff() and (select actor_id from audit_logs where action = 'project.archived'
      and target_id = p.id::text order by id desc limit 1) is distinct from p.owner_id then
    perform app.fail(403, 'archived_by_moderator');
  end if;
  v_to := case when p_archived then 'archived' when p.published_version_id is not null then 'published' else 'draft' end;
  if p_archived then
    update project_versions set state = 'draft', submitted_at = null where project_id = p.id and state = 'pending';
    update featured_projects set ended_at = now() where project_id = p.id and ended_at is null;
  end if;
  update projects set state = v_to, updated_at = now() where id = p.id;
  perform app.audit(case when p_archived then 'project.archived' else 'project.restored' end, 'project', p.id::text);
end $$;

create function app.delete_draft(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_user();
  if not app.owns(p_project) then perform app.fail(403, 'owner_only'); end if;
  delete from projects where id = p_project and published_at is null;
  if not found then perform app.fail(409, 'already_published'); end if;
end $$;

------------------------------------------------------------------ images and tags
create function app.image_limit() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform 1 from project_versions where id = new.version_id for update; -- serialises concurrent uploads
  if (select count(*) from project_images where version_id = new.version_id) >= 5 then perform app.fail(409, 'too_many_images'); end if;
  return new;
end $$;
create trigger image_limit before insert on public.project_images for each row execute function app.image_limit();

create function app.image_removed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if not exists (select from project_images where storage_path = old.storage_path) then
    insert into storage_garbage (storage_path) values (old.storage_path) on conflict do nothing;
  end if;
  return null;
end $$;
create trigger image_removed after delete on public.project_images for each row execute function app.image_removed();

create function app.avatar_removed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if old.avatar_path is not null then insert into storage_garbage (storage_path) values (old.avatar_path) on conflict do nothing; end if;
  return null;
end $$;
create trigger avatar_replaced after update of avatar_path on public.profiles for each row
  when (old.avatar_path is distinct from new.avatar_path) execute function app.avatar_removed();
create trigger avatar_removed after delete on public.profiles for each row execute function app.avatar_removed();

-- Replaces a draft's tags. Existing tags keep their official capitalisation.
create function app.set_tags(p_version uuid, p_names text[]) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare n text; v_slug text; v_tag tags;
begin
  if not exists (select from project_versions where id = p_version and state = 'draft' and app.can_edit(project_id)) then
    perform app.fail(404, 'project_not_found');
  end if;
  delete from project_tags where version_id = p_version;
  foreach n in array p_names loop
    n := btrim(regexp_replace(n, '\s+', ' ', 'g'));
    v_slug := app.slugify(replace(replace(n, '+', ' plus '), '#', ' sharp ')); -- keeps C, C++ and C# apart
    insert into tags (name, slug) values (n, v_slug) on conflict (slug) do nothing;
    select * into v_tag from tags where slug = v_slug;
    if v_tag.is_active then insert into project_tags values (p_version, v_tag.id) on conflict do nothing; end if;
  end loop;
  if (select count(*) from project_tags where version_id = p_version) > 8 then perform app.fail(422, 'too_many_tags'); end if;
end $$;

------------------------------------------------------------------ contributors
create function app.invite_member(p_project uuid, p_handle text, p_role text, p_can_edit boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_participant(); v_user uuid; v_title text;
begin
  if not app.owns(p_project) then perform app.fail(403, 'owner_only'); end if;
  select id into v_user from profiles where handle = p_handle and suspended_at is null;
  if v_user is null then perform app.fail(404, 'user_not_found'); end if;
  if v_user = v then perform app.fail(409, 'already_member'); end if;
  if (select count(*) from project_members where project_id = p_project and status in ('accepted', 'invited')) >= 20 then
    perform app.fail(409, 'team_full');
  end if;
  insert into project_members (project_id, user_id, role_title, can_edit, invited_by) values (p_project, v_user, p_role, p_can_edit, v)
  on conflict (project_id, user_id) do update set role_title = excluded.role_title, can_edit = excluded.can_edit, status = 'invited',
      invited_by = v, created_at = now(), responded_at = null
    where project_members.status in ('declined', 'removed');
  if not found then perform app.fail(409, 'already_member'); end if;
  select title into v_title from project_versions where project_id = p_project order by version_no desc limit 1;
  perform app.notify(v_user, 'invitation', p_project, jsonb_build_object('title', v_title, 'role', p_role));
end $$;

create function app.respond_invitation(p_member uuid, p_accept boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); m project_members; v_title text;
begin
  select * into m from project_members where id = p_member and user_id = v and status = 'invited';
  if m.id is null then perform app.fail(404, 'invitation_not_found'); end if;
  -- Same lock as set_vote, so a vote can never slip in beside an acceptance.
  perform 1 from projects where id = m.project_id for update;
  if p_accept then
    perform app.require_participant();
    update votes set active = false where project_id = m.project_id and user_id = v and active;
    update reviews set hidden_at = now() where project_id = m.project_id and reviewer_id = v and hidden_at is null;
  end if;
  update project_members set status = case when p_accept then 'accepted' else 'declined' end, responded_at = now() where id = m.id;
  if p_accept then
    select title into v_title from project_versions where project_id = m.project_id order by version_no desc limit 1;
    perform app.notify((select owner_id from projects where id = m.project_id), 'invitation_accepted', m.project_id, jsonb_build_object('title', v_title));
    perform app.refresh_search(m.project_id);
  end if;
end $$;

create function app.update_member(p_member uuid, p_role text, p_can_edit boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare m project_members;
begin
  perform app.require_user();
  select * into m from project_members where id = p_member and status in ('accepted', 'invited');
  if m.id is null or not app.owns(m.project_id) then perform app.fail(404, 'member_not_found'); end if;
  update project_members set role_title = p_role,
    can_edit = p_can_edit or user_id = (select owner_id from projects where id = m.project_id) where id = m.id;
end $$;

-- The owner may remove anyone but themself; anyone else may leave.
create function app.remove_member(p_member uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); m project_members;
begin
  select * into m from project_members where id = p_member and status in ('accepted', 'invited');
  if m.id is null or not (app.owns(m.project_id) or m.user_id = v) then perform app.fail(404, 'member_not_found'); end if;
  if m.user_id = (select owner_id from projects where id = m.project_id) then perform app.fail(409, 'owner_cannot_leave'); end if;
  update project_members set status = 'removed', can_edit = false, responded_at = now() where id = m.id;
  perform app.refresh_search(m.project_id);
end $$;

------------------------------------------------------------------ voting
create function app.set_vote(p_project uuid, p_active boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_participant();
begin
  perform 1 from projects where id = p_project and state = 'published' for no key update;
  if not found then perform app.fail(404, 'project_not_found'); end if;
  if app.is_member(p_project, v) then perform app.fail(403, 'own_project'); end if;
  if p_active then
    insert into votes (project_id, user_id) values (p_project, v)
    on conflict (project_id, user_id) do update set active = true where not votes.active; -- counted_at stays
  else
    update votes set active = false where project_id = p_project and user_id = v and active;
  end if;
end $$;

create function app.vote_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare was boolean := false; is_now boolean := false;
begin
  if tg_op <> 'INSERT' then was := old.active and not old.suspended; end if;
  if tg_op <> 'DELETE' then is_now := new.active and not new.suspended; end if;
  if was <> is_now then
    update projects set vote_count = vote_count + case when is_now then 1 else -1 end where id = coalesce(new.project_id, old.project_id);
  end if;
  if tg_op <> 'DELETE' then
    insert into vote_events (project_id, user_id, kind, counts) values (new.project_id, new.user_id,
      case when tg_op = 'INSERT' then 'cast'
           when new.suspended and not old.suspended then 'suspended'
           when old.suspended and not new.suspended then 'restored'
           when new.active then 'reactivated' else 'withdrawn' end, is_now);
  end if;
  return null;
end $$;
create trigger vote_changed after insert or update of active, suspended or delete on public.votes
  for each row execute function app.vote_changed();

create function app.vote_immutable() returns trigger language plpgsql as $$
begin
  if (new.project_id, new.user_id, new.counted_at) is distinct from (old.project_id, old.user_id, old.counted_at) then
    raise exception 'counted_at is permanent';
  end if;
  new.updated_at := now(); return new;
end $$;
create trigger vote_immutable before update on public.votes for each row execute function app.vote_immutable();

------------------------------------------------------------------ rankings (weeks and months are Asia/Manila)
create function app.period_start(p_period text, p_at timestamptz default now()) returns timestamptz language sql stable as $$
  select case p_period when 'week' then date_trunc('week', p_at at time zone 'Asia/Manila') at time zone 'Asia/Manila'
    when 'month' then date_trunc('month', p_at at time zone 'Asia/Manila') at time zone 'Asia/Manila'
    else '-infinity'::timestamptz end $$;

create function app.week_votes(p_project uuid) returns int language sql stable security definer set search_path = public, app, pg_temp as
$$ select count(*)::int from votes where project_id = p_project and active and not suspended and counted_at >= app.period_start('week') $$;

-- Shared tags count most, then category, then department. Reads published projects only.
create function app.related(p_project uuid, p_limit int) returns table (project_id uuid) language sql stable security definer set search_path = public, app, pg_temp as $$
  with me as (select v.id as version_id, v.category_id, v.primary_department_id from projects p join project_versions v on v.id = p.published_version_id where p.id = p_project and p.state = 'published'),
  shared as (select pt.version_id, count(*) as n from me join project_tags mine on mine.version_id = me.version_id join project_tags pt on pt.tag_id = mine.tag_id group by 1),
  scored as (select p.id, p.vote_count, 3 * coalesce(s.n, 0) + 2 * (v.category_id = me.category_id)::int + (v.primary_department_id = me.primary_department_id)::int as score
    from me cross join projects p join project_versions v on v.id = p.published_version_id left join shared s on s.version_id = v.id
    where p.state = 'published' and p.id <> p_project)
  select id from scored where score > 0 order by score desc, vote_count desc, id limit p_limit $$;

-- Order: votes, then who got there first, then earliest publication, then id. Never ambiguous.
create function app.leaderboard(p_period text, p_department text, p_category text, p_status text, p_limit int, p_offset int)
returns table (rank int, project_id uuid, votes int, total bigint) language sql stable security definer set search_path = public, app, pg_temp as $$
  with tally as (
    select v.project_id, count(*)::int as votes, max(v.counted_at) as reached_at from votes v
    where v.active and not v.suspended and v.counted_at >= app.period_start(p_period) group by v.project_id)
  select row_number() over (order by t.votes desc, t.reached_at, p.published_at, p.id)::int, p.id, t.votes, count(*) over ()
  from tally t join projects p on p.id = t.project_id and p.state = 'published'
  join profiles o on o.id = p.owner_id and o.verification_status = 'verified' and o.suspended_at is null
  join project_versions v on v.id = p.published_version_id
  where (p_department is null or exists (select from project_departments pd join departments d on d.id = pd.department_id where pd.project_id = p.id and d.slug = p_department))
    and (p_category is null or v.category_id = (select id from categories where slug = p_category))
    and (p_status is null or v.dev_status = p_status)
  order by 1 limit p_limit offset p_offset $$;

-- Archives every finished week that is not archived yet. Safe to run any number of times.
create function app.archive_weeks(p_now timestamptz default now()) returns int language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_current timestamptz := app.period_start('week', p_now); s timestamptz; e timestamptz; d date; n int := 0;
begin
  perform pg_advisory_xact_lock(hashtext('ubuild.archive_weeks'));
  select app.period_start('week', min(counted_at)) into s from votes;
  while s < v_current loop
    e := app.period_start('week', s + interval '8 days'); d := (s at time zone 'Asia/Manila')::date;
    insert into weekly_leaderboards (week_start, starts_at, ends_at) values (d, s, e) on conflict do nothing;
    if found then
      n := n + 1;
      insert into weekly_leaderboard_results (week_start, rank, project_id, project_title, creator_name, department_id, category_id, votes, total_votes)
      with at_close as ( -- each vote's state at the moment the week closed, from the event log
        select v.project_id, v.counted_at, ev.counts from votes v
        cross join lateral (select counts from vote_events x where x.project_id = v.project_id and x.user_id = v.user_id and x.created_at < e order by x.id desc limit 1) ev
        where v.counted_at < e),
      tally as (select project_id, count(*) filter (where counted_at >= s)::int as votes, count(*)::int as total,
          max(counted_at) filter (where counted_at >= s) as reached_at from at_close where counts group by 1)
      select d, row_number() over (order by t.votes desc, t.reached_at, p.published_at, p.id), p.id, pv.title, o.full_name,
        pv.primary_department_id, pv.category_id, t.votes, t.total
      from tally t join projects p on p.id = t.project_id and p.state = 'published' and p.published_at < e
      join profiles o on o.id = p.owner_id and o.verification_status = 'verified' and o.suspended_at is null
      join project_versions pv on pv.id = p.published_version_id
      where t.votes > 0 order by 2 limit 100;
      perform app.notify(m.user_id, 'leaderboard', r.project_id, jsonb_build_object('title', r.project_title, 'rank', r.rank, 'week_start', d))
        from weekly_leaderboard_results r join project_members m on m.project_id = r.project_id and m.status = 'accepted'
        where r.week_start = d and r.rank <= 3;
    end if;
    s := e;
  end loop;
  return n;
end $$;

------------------------------------------------------------------ comments and reviews
create function app.comment_guard() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_parent comments;
begin
  perform app.require_participant();
  if not app.is_published(new.project_id) then perform app.fail(404, 'project_not_found'); end if;
  if new.parent_id is not null then
    select * into v_parent from comments where id = new.parent_id;
    if v_parent.id is null or v_parent.project_id <> new.project_id or v_parent.deleted_at is not null then perform app.fail(404, 'comment_not_found'); end if;
    if v_parent.parent_id is not null then perform app.fail(422, 'reply_too_deep'); end if;
  end if;
  if (select count(*) from comments where author_id = new.author_id and created_at > now() - interval '1 minute') >= 5
    or exists (select from comments where author_id = new.author_id and project_id = new.project_id and body = new.body and created_at > now() - interval '10 minutes')
  then perform app.fail(429, 'slow_down'); end if;
  return new;
end $$;
create trigger comment_guard before insert on public.comments for each row execute function app.comment_guard();

create function app.comment_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_delta int := 0; v_author uuid; v_data jsonb;
begin
  if tg_op = 'INSERT' then v_delta := 1;
  elsif tg_op = 'DELETE' then if old.deleted_at is null then v_delta := -1; end if;
  elsif old.deleted_at is null and new.deleted_at is not null then v_delta := -1; end if;
  if v_delta <> 0 then update projects set comment_count = comment_count + v_delta where id = coalesce(new.project_id, old.project_id); end if;
  if tg_op = 'INSERT' then
    v_data := jsonb_build_object('title', (select v.title from projects p join project_versions v on v.id = p.published_version_id where p.id = new.project_id), 'comment_id', new.id);
    select author_id into v_author from comments where id = new.parent_id;
    perform app.notify(v_author, 'reply', new.project_id, v_data);
    perform app.notify(user_id, 'comment', new.project_id, v_data) from project_members
      where project_id = new.project_id and status = 'accepted' and user_id is distinct from v_author;
  end if;
  return null;
end $$;
create trigger comment_changed after insert or update of deleted_at or delete on public.comments for each row execute function app.comment_changed();

create function app.comment_vote_guard() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_participant();
  if exists (select from comments where id = new.comment_id and author_id = new.user_id) then perform app.fail(403, 'own_comment'); end if;
  if not exists (select from comments where id = new.comment_id and deleted_at is null) then perform app.fail(404, 'comment_not_found'); end if;
  return new;
end $$;
create trigger comment_vote_guard before insert on public.comment_votes for each row execute function app.comment_vote_guard();
create function app.comment_vote_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  update comments set helpful_count = helpful_count + case when tg_op = 'INSERT' then 1 else -1 end where id = coalesce(new.comment_id, old.comment_id);
  return null;
end $$;
create trigger comment_vote_changed after insert or delete on public.comment_votes for each row execute function app.comment_vote_changed();

create function app.review_guard() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if tg_op = 'UPDATE' and old.hidden_at is null and new.hidden_at is not null then return new; end if; -- moderation
  perform app.require_participant();
  if tg_op = 'UPDATE' and old.hidden_at is not null then perform app.fail(403, 'review_removed'); end if;
  if not app.is_published(new.project_id) then perform app.fail(404, 'project_not_found'); end if;
  if app.is_member(new.project_id, new.reviewer_id) then perform app.fail(403, 'own_project'); end if;
  new.updated_at := now(); return new;
end $$;
create trigger review_guard before insert or update on public.reviews for each row execute function app.review_guard();
create function app.review_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := coalesce(new.project_id, old.project_id); n int := 0; r int := 0;
begin
  if tg_op <> 'INSERT' and old.hidden_at is null then n := n - 1; r := r - old.rating; end if;
  if tg_op <> 'DELETE' and new.hidden_at is null then n := n + 1; r := r + new.rating; end if;
  update projects set review_count = review_count + n, rating_sum = rating_sum + r where id = v and (n <> 0 or r <> 0);
  if tg_op = 'INSERT' then
    perform app.notify(m.user_id, 'review', v, jsonb_build_object('title', pv.title, 'rating', new.rating)) from project_members m
      join projects p on p.id = m.project_id join project_versions pv on pv.id = p.published_version_id where m.project_id = v and m.status = 'accepted';
  end if;
  return null;
end $$;
create trigger review_changed after insert or update or delete on public.reviews for each row execute function app.review_changed();

create function app.record_view(p_project uuid, p_key text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if not app.is_published(p_project) or app.is_member(p_project, app.uid()) then return; end if;
  insert into project_views (project_id, viewed_on, viewer_key) values (p_project, (now() at time zone 'Asia/Manila')::date, p_key) on conflict do nothing;
  if found then update projects set view_count = view_count + 1 where id = p_project; end if;
end $$;

create function app.create_report(p_type text, p_id uuid, p_reason text, p_details text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user(); v_project uuid;
begin
  v_project := case p_type when 'project' then (select id from projects where id = p_id and state = 'published')
    when 'comment' then (select project_id from comments where id = p_id and deleted_at is null)
    when 'review' then (select project_id from reviews where id = p_id and hidden_at is null) end;
  if v_project is null then perform app.fail(404, 'target_not_found'); end if;
  insert into reports (reporter_id, target_type, target_id, project_id, reason, details) values (v, p_type, p_id, v_project, p_reason, p_details)
    on conflict (reporter_id, target_type, target_id) where status = 'open' do nothing;
end $$;

------------------------------------------------------------------ administration
create function app.verify_user(p_user uuid, p_approve boolean, p_note text, p_release_id boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator');
begin
  if v = p_user and p_approve then perform app.fail(403, 'self_action'); end if;
  if not p_approve and coalesce(btrim(p_note), '') = '' then perform app.fail(422, 'reason_required'); end if;
  if p_approve and exists (select from private_user_details where user_id = p_user and student_id is null) then perform app.fail(409, 'student_id_missing'); end if;
  if p_approve and not exists (select from auth.users where id = p_user and email_confirmed_at is not null) then perform app.fail(409, 'email_not_confirmed'); end if;
  update profiles set verification_status = case when p_approve then 'verified' else 'rejected' end,
    verified_at = case when p_approve then now() end where id = p_user;
  if not found then perform app.fail(404, 'user_not_found'); end if;
  update private_user_details set verification_note = p_note,
    student_id = case when p_release_id and not p_approve then null else student_id end where user_id = p_user;
  perform app.notify(p_user, 'verification', null, jsonb_build_object('approved', p_approve, 'note', p_note));
  perform app.audit(case when p_approve then 'user.verified' else 'user.rejected' end, 'user', p_user::text, jsonb_build_object('released_id', p_release_id and not p_approve));
end $$;

create function app.set_role(p_user uuid, p_role text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator'); v_old text := app.role_of(p_user);
begin
  if v = p_user then perform app.fail(403, 'self_action'); end if;
  if not exists (select from profiles where id = p_user) then perform app.fail(404, 'user_not_found'); end if;
  if p_role = 'member' then delete from user_roles where user_id = p_user;
  else insert into user_roles (user_id, role, granted_by) values (p_user, p_role, v)
    on conflict (user_id) do update set role = excluded.role, granted_by = v, granted_at = now(); end if;
  perform app.audit('user.role_changed', 'user', p_user::text, jsonb_build_object('from', v_old, 'to', p_role));
end $$;

create function app.set_suspended(p_user uuid, p_suspended boolean, p_reason text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator');
begin
  if v = p_user then perform app.fail(403, 'self_action'); end if;
  if p_suspended and coalesce(btrim(p_reason), '') = '' then perform app.fail(422, 'reason_required'); end if;
  update profiles set suspended_at = case when p_suspended then now() end where id = p_user;
  if not found then perform app.fail(404, 'user_not_found'); end if;
  update private_user_details set suspension_reason = case when p_suspended then p_reason end where user_id = p_user;
  update votes set suspended = p_suspended where user_id = p_user and suspended <> p_suspended;
  perform app.audit(case when p_suspended then 'user.suspended' else 'user.reinstated' end, 'user', p_user::text, jsonb_build_object('reason', p_reason));
end $$;

create function app.set_featured(p_project uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator');
begin
  if p_project is not null and not app.is_published(p_project) then perform app.fail(404, 'project_not_found'); end if;
  update featured_projects set ended_at = now() where ended_at is null;
  if p_project is not null then insert into featured_projects (project_id, featured_by) values (p_project, v); end if;
  perform app.audit('project.featured', 'project', p_project::text);
end $$;

create function app.moderate_content(p_type text, p_id uuid, p_reason text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_role('moderator');
  if p_type = 'comment' then update comments set deleted_at = now(), body = '' where id = p_id and deleted_at is null;
  else update reviews set hidden_at = now() where id = p_id and hidden_at is null; end if;
  if not found then perform app.fail(404, 'target_not_found'); end if;
  perform app.audit(p_type || '.removed', p_type, p_id::text, jsonb_build_object('reason', p_reason));
end $$;

create function app.resolve_report(p_id uuid, p_status text, p_note text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('moderator');
begin
  update reports set status = p_status, resolution_note = p_note, resolved_by = v, resolved_at = now() where id = p_id and status = 'open';
  if not found then perform app.fail(404, 'report_not_found'); end if;
  perform app.audit('report.' || p_status, 'report', p_id::text);
end $$;

-- Run before the auth user is deleted: team projects pass to the longest-standing contributor.
create function app.prepare_deletion(p_user uuid) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator'); r record;
begin
  if v = p_user then perform app.fail(403, 'self_action'); end if;
  if not exists (select from deletion_requests where user_id = p_user) then perform app.fail(409, 'no_deletion_request'); end if;
  for r in select p.id, (select m.user_id from project_members m where m.project_id = p.id and m.status = 'accepted' and m.user_id <> p_user
      order by m.responded_at, m.id limit 1) as heir from projects p where p.owner_id = p_user loop
    if r.heir is not null then
      update projects set owner_id = r.heir where id = r.id;
      update project_members set can_edit = true, role_title = 'Project Leader' where project_id = r.id and user_id = r.heir;
    end if;
  end loop;
  perform app.audit('account.deleted', 'user', p_user::text);
end $$;

create function app.audit_taxonomy() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.audit(tg_table_name || '.' || lower(tg_op), tg_table_name, coalesce(new.id, old.id)::text, jsonb_build_object('name', coalesce(new.name, old.name)));
  return null;
end $$;
create trigger audit_taxonomy after insert or update or delete on public.departments for each row execute function app.audit_taxonomy();
create trigger audit_taxonomy after insert or update or delete on public.categories for each row execute function app.audit_taxonomy();
create trigger audit_taxonomy after update or delete on public.tags for each row execute function app.audit_taxonomy();

-- Database owner only (SQL editor): promotes the first administrator.
create function app.bootstrap_admin(p_email text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid;
begin
  if exists (select from user_roles where role = 'administrator') then raise exception 'an administrator already exists'; end if;
  select p.id into v from profiles p join auth.users u on u.id = p.id where lower(u.email) = lower(p_email);
  if v is null then raise exception 'no registered account with that email'; end if;
  update profiles set verification_status = 'verified', verified_at = now() where id = v;
  insert into user_roles (user_id, role) values (v, 'administrator')
    on conflict (user_id) do update set role = 'administrator';
  perform app.audit('user.role_changed', 'user', v::text, '{"to": "administrator", "via": "bootstrap"}');
end $$;

create function app.user_email(p_user uuid) returns text language plpgsql stable security definer set search_path = public, app, pg_temp as $$
begin perform app.require_role('administrator'); return (select email from auth.users where id = p_user); end $$;

-- Retention: view keys 90 days, read notifications 180 days, closed reports 2 years.
create function app.purge_expired() returns void language sql security definer set search_path = public, app, pg_temp as $$
  delete from project_views where viewed_on < current_date - 90;
  delete from notifications where read_at < now() - interval '180 days';
  delete from reports where status <> 'open' and resolved_at < now() - interval '2 years';
$$;

------------------------------------------------------------------ read models (SECURITY INVOKER: RLS decides what each caller sees)
create function app.department_json(d public.departments) returns jsonb language sql stable as
$$ select jsonb_build_object('id', d.id, 'name', d.name, 'abbr', d.abbr, 'slug', d.slug, 'color', d.color, 'icon', d.icon) $$;

create function app.person(p_user uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'handle', p.handle, 'name', p.full_name, 'avatar', left(md5(p.avatar_path), 8),
    'affiliation', p.affiliation, 'verified', p.verification_status = 'verified', 'department', app.department_json(d))
  from public.profiles p join public.departments d on d.id = p.department_id where p.id = p_user $$;

create function app.project_card(p_project uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'slug', p.slug, 'title', v.title, 'short_description', v.short_description,
    'cover', (select jsonb_build_object('id', i.id, 'width', i.width, 'height', i.height, 'alt', coalesce(i.alt_text, i.caption))
       from public.project_images i where i.version_id = v.id order by i.is_cover desc, i.position limit 1),
    'department', app.department_json(d), 'category', jsonb_build_object('name', c.name, 'slug', c.slug),
    'dev_status', v.dev_status, 'project_type', v.project_type, 'creator', app.person(p.owner_id),
    'team_size', (select count(*) from public.project_members m where m.project_id = p.id and m.status = 'accepted'),
    'votes', p.vote_count, 'review_count', p.review_count,
    'rating', case when p.review_count > 0 then round(p.rating_sum::numeric / p.review_count, 1)::float8 end, 'published_at', p.published_at)
  from public.projects p join public.project_versions v on v.id = p.published_version_id
  join public.departments d on d.id = v.primary_department_id join public.categories c on c.id = v.category_id
  where p.id = p_project $$;

create view public.platform_stats with (security_invoker = true) as
  select (select count(*) from public.projects where state = 'published') as projects,
    (select count(distinct m.user_id) from public.project_members m join public.projects p on p.id = m.project_id and p.state = 'published'
       join public.profiles u on u.id = m.user_id and u.verification_status = 'verified' where m.status = 'accepted') as creators,
    (select count(distinct pd.department_id) from public.project_departments pd join public.projects p on p.id = pd.project_id and p.state = 'published') as departments,
    (select coalesce(sum(vote_count), 0)::bigint from public.projects where state = 'published') as votes;

------------------------------------------------------------------ realtime: one private topic per user, payload carries no content
create function app.push_notification() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  begin
    perform realtime.send(jsonb_build_object('id', new.id, 'kind', new.kind), 'notification', 'user:' || new.user_id, true);
  exception when others then null; -- the row is saved; realtime is only a nudge
  end;
  return null;
end $$;
create trigger push_notification after insert on public.notifications for each row execute function app.push_notification();
