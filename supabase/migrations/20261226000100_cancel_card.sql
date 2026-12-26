-- Same behaviour. Looking the caller up first, like every other function, keeps `supabase db lint` from running the check while it plans the update.
create or replace function app.cancel_card() returns void language plpgsql security definer set search_path = public, app, pg_temp as $$
declare v uuid := app.require_user();
begin
  update card_requests set state = 'cancelled' where user_id = v and state = 'requested';
  if not found then perform app.fail(409, 'card_not_cancellable'); end if;
end $$;
