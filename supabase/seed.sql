-- DEVELOPMENT ONLY. Runs on `supabase start` / `supabase db reset`, never on `supabase db push`.
-- Every person and project below is invented. Password for all accounts: ubuild-dev-2026
alter role ubuild_api login password 'ubuild_api_dev';

create function pg_temp.person(p_email text, p_first text, p_last text, p_dept text, p_sid text, p_aff text default 'student') returns uuid language plpgsql as $$
declare v uuid := gen_random_uuid();
begin
  insert into auth.users (instance_id, id, aud, role, email, encrypted_password, email_confirmed_at, raw_app_meta_data, raw_user_meta_data, created_at, updated_at,
      confirmation_token, recovery_token, email_change, email_change_token_new)
    values ('00000000-0000-0000-0000-000000000000', v, 'authenticated', 'authenticated', p_email, extensions.crypt('ubuild-dev-2026', extensions.gen_salt('bf')), now(),
      '{"provider":"email","providers":["email"]}', '{}', now(), now(), '', '', '', '');
  insert into auth.identities (provider_id, user_id, identity_data, provider, last_sign_in_at, created_at, updated_at)
    values (v::text, v, jsonb_build_object('sub', v, 'email', p_email, 'email_verified', true), 'email', now(), now(), now());
  perform app.create_account(v, jsonb_build_object('first_name', p_first, 'surname', p_last, 'birthdate', '2003-05-14', 'phone', '09170000000',
    'student_id', p_sid, 'affiliation', p_aff, 'department_id', (select id from public.departments where abbr = p_dept)));
  return v;
end $$;

create function pg_temp.act_as(p uuid) returns void language sql as $$ select set_config('app.user_id', p::text, false) $$;

create function pg_temp.publish(p_owner uuid, p_staff uuid, p_title text, p_short text, p_md text, p_cat text, p_status text, p_type text, p_tags text[]) returns uuid language plpgsql as $$
declare v uuid; d uuid;
begin
  perform pg_temp.act_as(p_owner);
  v := app.create_project(p_title); d := app.open_draft(v);
  update public.project_versions set short_description = p_short, description_md = p_md, dev_status = p_status, project_type = p_type,
    category_id = (select id from public.categories where slug = p_cat), academic_year = '2026-2027' where id = d;
  perform app.set_tags(d, p_tags);
  perform app.submit_project(v);
  perform pg_temp.act_as(p_staff);
  perform app.review_project(v, true, null);
  return v;
end $$;

do $$
declare admin uuid; modr uuid; ana uuid; ben uuid; cara uuid; dan uuid; p1 uuid; p2 uuid; p3 uuid; p4 uuid; m uuid;
begin
  admin := pg_temp.person('admin@ubuild.test', 'Demo', 'Administrator', 'CPE', '19-0001-001', 'alumni');
  perform app.bootstrap_admin('admin@ubuild.test');
  update public.profiles set is_ceo = true where id = admin; -- the main administrator, who appoints the others below
  modr := pg_temp.person('moderator@ubuild.test', 'Demo', 'Moderator', 'CS', '20-0002-002', 'alumni');
  ana := pg_temp.person('ana@ubuild.test', 'Ana', 'Sample', 'CPE', '22-1001-001');
  ben := pg_temp.person('ben@ubuild.test', 'Ben', 'Sample', 'ME', '22-1002-002');
  cara := pg_temp.person('cara@ubuild.test', 'Cara', 'Sample', 'ARCH', '23-1003-003');
  dan := pg_temp.person('dan@ubuild.test', 'Dan', 'Sample', 'CS', '21-1004-004', 'alumni');
  perform pg_temp.person('pending@ubuild.test', 'Pia', 'Pending', 'CE', '24-1005-005');

  perform pg_temp.act_as(admin);
  perform app.verify_user(u, true, null, false) from unnest(array[modr, ana, ben, cara, dan]) u;
  perform app.set_role(modr, 'moderator');

  p1 := pg_temp.publish(ana, modr, 'Tide Gauge for Coastal Barangays', 'A solar-powered water level sensor that texts barangay officials when the tide passes a set mark.',
    E'## Why we built it\n\nCoastal roads flood before anyone notices. This sensor watches the water so people do not have to.\n\n- Ultrasonic sensor in a PVC stilling well\n- ESP32 that sleeps between readings\n- SMS alerts through a GSM module\n\n## How it works\n\n1. The board wakes every five minutes.\n2. It takes nine readings and keeps the median.\n3. If the level crosses the mark, it sends one text and stays quiet for an hour.\n\n```c\nfloat level = median(readings, 9);\nif (level > threshold) send_sms(level);\n```\n\n## What is next\n\nWe want to test the enclosure through a full rainy season and measure how the battery holds up.',
    'iot', 'prototype', 'team', array['ESP32', 'IoT', 'Embedded Systems', 'Sustainability']);
  p2 := pg_temp.publish(ben, modr, 'Hand-Cranked Coconut Dehusker', 'A dehusker one person can run without electricity, built from salvaged bicycle parts.',
    E'The frame is angle bar and the drive train comes from two scrapped bicycles.\n\nA lever sets the bite depth, so husks of different thickness come off without re-adjusting the machine.',
    'engineering-design', 'completed', 'individual', array['SolidWorks', 'Sustainability']);
  p3 := pg_temp.publish(cara, modr, 'Bamboo Covered Court', 'A covered court design that uses treated bamboo arches in place of steel trusses.',
    E'A thesis proposal for a barangay covered court with a 14-metre span.\n\nJoints are bolted, not lashed, so members can be replaced one at a time.',
    'architecture', 'concept', 'individual', array['AutoCAD', 'Sustainability']);
  p4 := pg_temp.publish(dan, modr, 'Jeepney Route Finder', 'Type where you are and where you are going, and get the jeepneys to ride and where to transfer.',
    E'Routes were recorded by riding each line with a GPS logger.\n\nThe search runs in the browser and works offline after the first visit.',
    'web-application', 'deployed', 'individual', array['Svelte', 'Rust']);

  insert into public.badge_offers (user_id, emailed_at, accepted_at) select id, now(), now() from public.profiles where id in (ana, ben, dan); -- Cara can still claim hers
  perform pg_temp.act_as(ana);
  perform app.invite_member(p1, (select handle from public.profiles where id = ben), 'Mechanical Designer', false);
  select id into m from public.project_members where project_id = p1 and user_id = ben;
  perform pg_temp.act_as(ben); perform app.respond_invitation(m, true);

  perform pg_temp.act_as(cara); perform app.set_vote(p1, true); perform app.set_vote(p4, true);
  perform pg_temp.act_as(dan); perform app.set_vote(p1, true); perform app.set_vote(p2, true);
  perform pg_temp.act_as(ana); perform app.set_vote(p4, true); perform app.set_vote(p3, true);
  perform pg_temp.act_as(cara);
  insert into public.reviews (project_id, reviewer_id, rating, body) values (p1, cara, 5, 'Clear build notes, and the hour-long quiet period is a thoughtful touch.');
  perform pg_temp.act_as(admin); perform app.set_senator(u, true) from unnest(array[modr, cara, dan]) u;
  insert into public.spotlight_votes (week_start, user_id, project_id, voted_at) -- last week's vote, so the billboard has a winner
    select app.period_start('week', now() - interval '7 days'), u, p1, now() - interval '7 days' from unnest(array[modr, cara, dan]) u;
  insert into public.posts (title, excerpt, body_md, author_id) values ('Start small and ship it', 'What earlier teams wish they had known before their first prototype.',
    E'## Pick one problem\n\nThe projects that reached people solved **one** problem well.\n\n- Write down who it is for\n- Build the smallest thing that helps them\n- Show it to someone in the first week\n\n## Leave notes\n\nThe next team starts where your notes end.', admin),
    ('Writing notes the next team can use', '', 'A draft that visitors must not see.', admin);
  update public.posts set published_at = now() where title = 'Start small and ship it';
end $$;
select set_config('app.user_id', '', false);
