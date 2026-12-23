-- The main administrator's own projects go public without a review, and every project card carries its team.
-- Functions are changed in place; a piece that is not found stops the migration instead of being skipped.
do $do$
declare c record; v_def text;
begin
  for c in select * from (values
    ('app.submit_project(uuid)', '  perform app.notify(r.user_id, ''submission''',
     '  -- Nobody has to look at the main administrator''s own work.' || chr(10)
     || '  if app.is_owner() then perform app.review_project(p.id, true, null); return; end if;' || chr(10)
     || '  perform app.notify(r.user_id, ''submission'''),
    ('app.review_project(uuid,boolean,text)', 'if app.is_member(p_project, v_staff) then', 'if app.is_member(p_project, v_staff) and not app.is_owner() then'),
    ('app.review_project(uuid,boolean,text)', 'm.status = ''accepted'' and m.can_edit;', 'm.status = ''accepted'' and m.can_edit and m.user_id <> v_staff;'),
    ('app.project_card(uuid)', '''votes'', p.vote_count,',
     '''team'', coalesce((select jsonb_agg(jsonb_build_object(''person'', app.person(m.user_id), ''role_title'', m.role_title)' || chr(10)
     || '       order by m.user_id = p.owner_id desc, m.responded_at) from public.project_members m where m.project_id = p.id and m.status = ''accepted''), ''[]''),' || chr(10)
     || '    ''votes'', p.vote_count,')
  ) as t (fn, find, put) loop
    v_def := pg_get_functiondef(c.fn::regprocedure);
    if position(c.put in v_def) > 0 then continue; end if; -- already done
    if position(c.find in v_def) = 0 then raise exception 'piece not found in %', c.fn; end if;
    execute replace(v_def, c.find, c.put);
  end loop;
end $do$;
