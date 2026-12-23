-- The mark of the person who runs UBuild. One account at most, and set only by the database owner:
-- the API's role has no update grant on this column, so nobody can hand it out from the website.
alter table public.profiles add column is_ceo boolean not null default false;
create unique index profiles_one_ceo on public.profiles (is_ceo) where is_ceo;
update public.profiles set is_ceo = true where id = (select id from public.profiles where title ilike 'CEO%' order by created_at limit 1);

create or replace function app.person(p_user uuid) returns jsonb language sql stable as $$
  select jsonb_build_object('id', p.id, 'handle', p.handle, 'name', p.full_name, 'avatar', left(md5(p.avatar_path), 8),
    'affiliation', coalesce(p.title, p.affiliation),
    'verified', p.verification_status = 'verified' and (p.title is not null or p.is_ceo or o.accepted_at is not null),
    'pioneer', p.verification_status = 'verified' and o.accepted_at is not null,
    'ceo', p.verification_status = 'verified' and p.is_ceo,
    'department', app.department_json(d))
  from public.profiles p join public.departments d on d.id = p.department_id left join public.badge_offers o on o.user_id = p.id where p.id = p_user $$;

-- What the whole site looks like at the moment. A single row.
create table public.site_settings (
  id boolean primary key default true check (id),
  theme text not null default 'none' check (theme in ('none', 'christmas', 'new_year', 'valentines', 'graduation', 'fiesta', 'halloween'))
);
insert into public.site_settings default values;
alter table public.site_settings enable row level security;
revoke all on public.site_settings from anon, authenticated;
grant select on public.site_settings to ubuild_api;
create policy read_site on public.site_settings for select to ubuild_api using (true);

create function app.set_theme(p_theme text) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_role('administrator');
  begin
    update site_settings set theme = p_theme;
  exception when check_violation or not_null_violation then
    perform app.fail(422, 'unknown_theme');
  end;
  perform app.audit('site.theme', 'site', p_theme);
end $$;
revoke execute on function app.set_theme from public;
grant execute on function app.set_theme to ubuild_api;
