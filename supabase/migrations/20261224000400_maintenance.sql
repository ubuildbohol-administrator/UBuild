-- A switch that closes the site to visitors while work is done. Staff still get in, so they can turn it back off.
alter table public.site_settings add column maintenance boolean not null default false;

create function app.set_maintenance(p_on boolean) returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
begin
  perform app.require_role('administrator');
  update site_settings set maintenance = p_on;
  perform app.audit('site.maintenance', 'site', case when p_on then 'on' else 'off' end);
end $$;
revoke execute on function app.set_maintenance from public;
grant execute on function app.set_maintenance to ubuild_api;
