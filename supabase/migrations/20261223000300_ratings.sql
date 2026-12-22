-- Stars can be given without writing anything, and projects can be ranked by them.
alter table public.reviews drop constraint reviews_body_check;
alter table public.reviews add constraint reviews_body_check check (body = '' or char_length(btrim(body)) between 10 and 3000);

-- The average as if everyone started with five 3-star ratings, so one perfect score does not beat many good ones.
create function app.star_score(p_sum int, p_count int) returns numeric language sql immutable set search_path = pg_catalog, pg_temp as
$$ select case when p_count > 0 then (p_sum + 15)::numeric / (p_count + 5) end $$;

-- 'rated' ranks by stars instead of votes, over all time.
create or replace function app.leaderboard(p_period text, p_department text, p_category text, p_status text, p_limit int, p_offset int)
returns table (rank int, project_id uuid, votes int, total bigint) language sql stable security definer set search_path = public, app, pg_temp as $$
  with tally as (
    select v.project_id, count(*)::int as votes, max(v.counted_at) as reached_at, null::numeric as score, 0 as ratings from votes v
    where p_period <> 'rated' and v.active and not v.suspended and v.counted_at >= app.period_start(p_period) group by v.project_id
    union all select id, vote_count, null, app.star_score(rating_sum, review_count), review_count from projects where p_period = 'rated' and review_count > 0)
  select row_number() over (order by t.score desc nulls last, t.ratings desc, t.votes desc, t.reached_at, p.published_at, p.id)::int, p.id, t.votes, count(*) over ()
  from tally t join projects p on p.id = t.project_id and p.state = 'published'
  join profiles o on o.id = p.owner_id and o.verification_status = 'verified' and o.suspended_at is null
  join project_versions v on v.id = p.published_version_id
  where (p_department is null or exists (select from project_departments pd join departments d on d.id = pd.department_id where pd.project_id = p.id and d.slug = p_department))
    and (p_category is null or v.category_id = (select id from categories where slug = p_category))
    and (p_status is null or v.dev_status = p_status)
  order by 1 limit p_limit offset p_offset $$;

-- As before, except that 'rating' now sorts by the same score as the ranking.
create or replace function app.discover(p_q text, p_department text, p_category text, p_status text, p_type text, p_tags text[], p_sort text, p_limit int, p_offset int)
returns table (project_id uuid, total bigint) language plpgsql stable security definer set search_path = public, app, pg_temp as $fn$
declare v_order text := case p_sort
  when 'trending' then 'coalesce(w.votes, 0) desc, p.vote_count desc, p.published_at desc'
  when 'votes' then 'p.vote_count desc, p.published_at'
  when 'rating' then 'app.star_score(p.rating_sum, p.review_count) desc nulls last, p.review_count desc'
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
