-- LOCAL LOAD TESTS ONLY. Adds 4,000 invented people, 3,000 projects, about 90,000 votes, 24,000 comments and 9,000 reviews.
-- Remove everything again with `supabase db reset`. Refuses to run anywhere without the development seed.
\set ON_ERROR_STOP on
begin;
do $$ begin
  if not exists (select from auth.users where email = 'admin@ubuild.test') then raise 'This is not a development database.'; end if;
end $$;
-- Skips triggers: the counters are filled in at the end instead of row by row.
set local session_replication_role = replica;
select setseed(0.42);
create temp table u on commit drop as select row_number() over () n, gen_random_uuid() id from generate_series(1, 4000);
create temp table d on commit drop as select row_number() over (order by sort_order) n, id from departments;
create temp table c on commit drop as select row_number() over (order by sort_order) n, id from categories;
create temp table w on commit drop as select row_number() over () n, w from unnest(string_to_array(
  'solar water rice bamboo smart campus mobile robot sensor traffic health library harvest coastal drone energy flood market tutor music fishing weather parking recycling classroom bridge soil hybrid modular portable', ' ')) w;
insert into auth.users (instance_id, id, aud, role, email, created_at, updated_at)
  select '00000000-0000-0000-0000-000000000000', id, 'authenticated', 'authenticated', 'load' || n || '@load.test', now(), now() from u;
insert into profiles (id, handle, first_name, surname, department_id, affiliation, verification_status)
  select u.id, 'load-' || u.n, 'Load', 'Person', d.id, 'student', 'verified' from u join d on d.n = 1 + u.n % (select count(*) from d);
create temp table p on commit drop as
  select n, gen_random_uuid() id, gen_random_uuid() v, now() - random() * interval '300 days' as at,
    (select string_agg(initcap(w), ' ') from w where w.n in (1 + g.n % 30, 1 + g.n * 7 % 30, 1 + g.n / 30 % 30)) || ' ' || n title from generate_series(1, 3000) g(n);
insert into projects (id, owner_id, slug, state, published_version_id, published_at, view_count, created_at)
  select p.id, u.id, 'load-' || p.n, 'published', p.v, p.at, (random() * 500)::int, p.at from p join u on u.n = 1 + p.n % 4000;
insert into project_versions (id, project_id, version_no, state, title, short_description, description_md, primary_department_id, category_id, dev_status)
  select p.v, p.id, 1, 'approved', p.title, 'An invented project for load tests: ' || lower(p.title), repeat('It explains how the ' || lower(p.title) || ' was built and tested. ', 25), d.id, c.id,
    (array['concept', 'in_development', 'prototype', 'completed', 'deployed'])[1 + p.n % 5]
  from p join u on u.n = 1 + p.n % 4000 join d on d.n = 1 + u.n % (select count(*) from d) join c on c.n = 1 + p.n % (select count(*) from c);
insert into project_departments (project_id, department_id, is_primary) select id, (select primary_department_id from project_versions where id = p.v), true from p;
insert into project_members (project_id, user_id, role_title, status) select id, owner_id, 'Project Leader', 'accepted' from projects where slug like 'load-%';
insert into project_tags (version_id, tag_id) select p.v, t.id from p cross join lateral (select id from tags where p.n > 0 order by random() limit 3) t;
-- Squared randomness: a few projects collect most of the votes, and a tenth of all votes fall in this week.
insert into votes (project_id, user_id, counted_at)
  select p.id, u.id, case when g % 10 = 0 then app.period_start('week') + random() * (now() - app.period_start('week')) else greatest(p.at, now() - random() * interval '200 days') end
  from (select g, 1 + (power(random(), 2) * 2999)::int pn, 1 + (random() * 3999)::int un from generate_series(1, 95000) g) r join p on p.n = pn join u on u.n = un and un <> 1 + pn % 4000 -- nobody votes for their own
  on conflict do nothing;
insert into vote_events (project_id, user_id, kind, counts, created_at) select project_id, user_id, 'cast', true, counted_at from votes v where not exists (select from vote_events e where e.project_id = v.project_id and e.user_id = v.user_id);
insert into comments (project_id, author_id, body, created_at)
  select p.id, u.id, 'An invented comment for load tests, number ' || g, now() - random() * interval '100 days'
  from (select g, 1 + (power(random(), 2) * 2999)::int pn, 1 + (random() * 3999)::int un from generate_series(1, 24000) g) r join p on p.n = pn join u on u.n = un;
insert into reviews (project_id, reviewer_id, rating, body)
  select p.id, u.id, 3 + (random() * 2)::int, 'An invented review for load tests.'
  from (select 1 + (power(random(), 2) * 2999)::int pn, 1 + (random() * 3999)::int un from generate_series(1, 9000)) r join p on p.n = pn join u on u.n = un on conflict do nothing;
update projects x set
  vote_count = (select count(*) from votes where project_id = x.id and active and not suspended),
  comment_count = (select count(*) from comments where project_id = x.id and deleted_at is null),
  review_count = (select count(*) from reviews where project_id = x.id), rating_sum = (select coalesce(sum(rating), 0) from reviews where project_id = x.id)
  where slug like 'load-%';
do $$ begin perform app.refresh_search(id) from projects where slug like 'load-%'; end $$;
commit;
vacuum analyze;
select (select count(*) from projects) projects, (select count(*) from votes) votes, (select count(*) from comments) comments, (select count(*) from reviews) reviews;
