-- Project logos, a spotlight with several picks, and a blog written by administrators.

------------------------------------------------------------------ logos
-- The logo belongs to a version, so it is reviewed together with everything else a visitor sees.
alter table public.project_versions add column logo_path text;
create index project_versions_logo_idx on public.project_versions (logo_path) where logo_path is not null;
grant update (logo_path) on public.project_versions to ubuild_api;

create function app.logo_removed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if not exists (select from project_versions where logo_path = old.logo_path) then -- versions share the file
    insert into storage_garbage (storage_path) values (old.logo_path) on conflict do nothing;
  end if;
  return null;
end $$;
create trigger logo_replaced after update of logo_path on public.project_versions for each row
  when (old.logo_path is not null and old.logo_path is distinct from new.logo_path) execute function app.logo_removed();
create trigger logo_removed after delete on public.project_versions for each row
  when (old.logo_path is not null) execute function app.logo_removed();

create or replace function app.open_draft(p_project uuid) returns uuid language plpgsql security definer set search_path = public, app, pg_temp as $$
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
      download_url, other_url, youtube_id, logo_path)
    select project_id, (select max(version_no) + 1 from project_versions where project_id = p.id), title, short_description,
      description_md, primary_department_id, category_id, dev_status, project_type, started_on, completed_on, academic_year,
      website_url, github_url, docs_url, download_url, other_url, youtube_id, logo_path
    from project_versions where id = p.published_version_id returning id into v_new;
  insert into project_images (version_id, storage_path, width, height, caption, alt_text, position, is_cover)
    select v_new, storage_path, width, height, caption, alt_text, position, is_cover from project_images where version_id = p.published_version_id;
  insert into project_tags (version_id, tag_id) select v_new, tag_id from project_tags where version_id = p.published_version_id;
  return v_new;
end $$;

create or replace function app.project_card(p_project uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'slug', p.slug, 'title', v.title, 'short_description', v.short_description,
    'cover', (select jsonb_build_object('id', i.id, 'width', i.width, 'height', i.height, 'alt', coalesce(i.alt_text, i.caption))
       from public.project_images i where i.version_id = v.id order by i.is_cover desc, i.position limit 1),
    'logo', right(v.logo_path, 36), 'department', app.department_json(d), 'category', jsonb_build_object('name', c.name, 'slug', c.slug),
    'dev_status', v.dev_status, 'project_type', v.project_type, 'creator', app.person(p.owner_id),
    'team_size', (select count(*) from public.project_members m where m.project_id = p.id and m.status = 'accepted'),
    'votes', p.vote_count, 'review_count', p.review_count,
    'rating', case when p.review_count > 0 then round(p.rating_sum::numeric / p.review_count, 1)::float8 end, 'published_at', p.published_at)
  from public.projects p join public.project_versions v on v.id = p.published_version_id
  join public.departments d on d.id = v.primary_department_id join public.categories c on c.id = v.category_id
  where p.id = p_project $$;

------------------------------------------------------------------ spotlight
-- Several projects can be in the spotlight; the newest pick is the one on the home page.
drop index public.featured_projects_current_idx;
create unique index featured_projects_current_idx on public.featured_projects (project_id) where ended_at is null;

drop function app.set_featured(uuid);
create function app.set_featured(p_project uuid, p_on boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_role('administrator');
begin
  if p_on then
    if not app.is_published(p_project) then perform app.fail(404, 'project_not_found'); end if;
    if not app.can_participate((select owner_id from projects where id = p_project)) then perform app.fail(409, 'owner_not_verified'); end if;
    insert into featured_projects (project_id, featured_by) values (p_project, v) on conflict do nothing;
  else
    update featured_projects set ended_at = now() where project_id = p_project and ended_at is null;
  end if;
  perform app.audit(case when p_on then 'project.featured' else 'project.unfeatured' end, 'project', p_project::text);
end $$;

------------------------------------------------------------------ blog
create table public.posts (
  id uuid primary key default gen_random_uuid(),
  slug text not null unique,
  title text not null check (char_length(title) between 3 and 120),
  excerpt text not null default '' check (char_length(excerpt) <= 200),
  body_md text not null default '' check (char_length(body_md) <= 40000),
  cover_path text,
  author_id uuid references public.profiles (id) on delete set null,
  published_at timestamptz, -- null while it is a draft
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index posts_published_idx on public.posts (published_at desc) where published_at is not null;
create index posts_author_idx on public.posts (author_id);
create trigger touch before update on public.posts for each row execute function app.touch();

-- The address follows the title until the post is published, and never changes after that.
create function app.post_slug() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v_base text := app.slugify(new.title); n int := 1;
begin
  new.slug := v_base;
  while exists (select from posts where slug = new.slug and id <> new.id) loop n := n + 1; new.slug := v_base || '-' || n; end loop;
  return new;
end $$;
create trigger post_slug before insert on public.posts for each row execute function app.post_slug();
create trigger post_slug_follows before update of title on public.posts for each row
  when (old.published_at is null) execute function app.post_slug();

create function app.post_changed() returns trigger language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  if tg_op <> 'INSERT' and old.cover_path is not null and (tg_op = 'DELETE' or old.cover_path is distinct from new.cover_path) then
    insert into storage_garbage (storage_path) values (old.cover_path) on conflict do nothing;
  end if;
  perform app.audit(case when tg_op = 'UPDATE' and old.published_at is null and new.published_at is not null then 'post.published'
      when tg_op = 'UPDATE' and old.published_at is not null and new.published_at is null then 'post.unpublished'
      else 'post.' || lower(tg_op) end, 'post', coalesce(new.id, old.id)::text, jsonb_build_object('title', coalesce(new.title, old.title)));
  return null;
end $$;
create trigger post_changed after insert or update or delete on public.posts for each row execute function app.post_changed();

create function app.post_card(p public.posts) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'slug', p.slug, 'title', p.title, 'excerpt', p.excerpt, 'cover', right(p.cover_path, 36),
    'author', app.person(p.author_id), 'published_at', p.published_at, 'updated_at', p.updated_at,
    'minutes', greatest(1, round(array_length(regexp_split_to_array(btrim(p.body_md), '\s+'), 1) / 200.0)::int)) $$;

alter table public.posts enable row level security;
grant select, delete, insert (title, author_id), update (title, excerpt, body_md, cover_path, published_at) on public.posts to ubuild_api;
create policy read_posts on public.posts for select to ubuild_api using (published_at is not null or (select app.is_admin()));
create policy admin_insert on public.posts for insert to ubuild_api with check ((select app.is_admin()) and author_id = (select app.uid()));
create policy admin_update on public.posts for update to ubuild_api using ((select app.is_admin())) with check ((select app.is_admin()));
create policy admin_delete on public.posts for delete to ubuild_api using ((select app.is_admin()));

revoke execute on all functions in schema app from public;
grant execute on function app.set_featured, app.post_card to ubuild_api;
