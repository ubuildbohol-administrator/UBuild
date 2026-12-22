-- UBuild core schema. Functions and policies follow in later migrations.
-- `app` holds functions and is never exposed through PostgREST.
create schema if not exists app;

-- The Rust API connects as this role: not an owner and no BYPASSRLS, so RLS applies to it.
-- LOGIN and a password are granted per environment (see docs/DEPLOYMENT.md), never in a migration.
do $$ begin
  if not exists (select from pg_roles where rolname = 'ubuild_api') then
    create role ubuild_api nologin noinherit nobypassrls;
  end if;
end $$;

------------------------------------------------------------------ taxonomy
create table public.departments (
  id uuid primary key default gen_random_uuid(),
  name text not null unique check (char_length(name) between 2 and 80),
  abbr text not null unique check (abbr ~ '^[A-Z]{2,6}$'),
  slug text not null unique check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  color text not null check (color ~ '^#[0-9a-f]{6}$'),
  icon text not null check (icon ~ '^[a-z0-9-]{2,40}$'),
  is_active boolean not null default true,
  sort_order int not null default 0,
  created_at timestamptz not null default now()
);

create table public.categories (
  id uuid primary key default gen_random_uuid(),
  name text not null unique check (char_length(name) between 2 and 60),
  slug text not null unique check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  is_active boolean not null default true,
  sort_order int not null default 0,
  created_at timestamptz not null default now()
);

create table public.tags (
  id uuid primary key default gen_random_uuid(),
  name text not null check (char_length(name) between 1 and 40),
  slug text not null unique check (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  is_active boolean not null default true,
  created_at timestamptz not null default now()
);

------------------------------------------------------------------ people
-- Public facts only. Anything private lives in private_user_details.
create table public.profiles (
  id uuid primary key references auth.users (id) on delete cascade,
  handle text not null unique check (handle ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
  first_name text not null check (char_length(first_name) between 1 and 60),
  surname text not null check (char_length(surname) between 1 and 60),
  full_name text generated always as (first_name || ' ' || surname) stored,
  department_id uuid not null references public.departments (id),
  affiliation text not null check (affiliation in ('student', 'alumni')),
  verification_status text not null default 'pending'
    check (verification_status in ('pending', 'verified', 'rejected')),
  verified_at timestamptz,
  suspended_at timestamptz,
  avatar_path text,
  bio text not null default '' check (char_length(bio) <= 600),
  github_url text check (github_url ~ '^https://' and char_length(github_url) <= 300),
  linkedin_url text check (linkedin_url ~ '^https://' and char_length(linkedin_url) <= 300),
  portfolio_url text check (portfolio_url ~ '^https?://' and char_length(portfolio_url) <= 300),
  is_public boolean not null default true,
  show_achievements boolean not null default true,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create index profiles_verification_idx on public.profiles (verification_status, created_at);
create index profiles_department_idx on public.profiles (department_id);

create table public.private_user_details (
  user_id uuid primary key references public.profiles (id) on delete cascade,
  middle_name text check (char_length(middle_name) between 1 and 60),
  birthdate date not null check (birthdate > date '1900-01-01'),
  phone text not null check (phone ~ '^\+?[0-9]{7,15}$'),
  -- Null only after an administrator releases an ID from a rejected account.
  student_id text unique check (student_id ~ '^[0-9]{2}-[0-9]{4}-[0-9]{3}$'),
  verification_note text check (char_length(verification_note) <= 500),
  suspension_reason text check (char_length(suspension_reason) <= 500),
  privacy_consent_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

-- No row means Member.
create table public.user_roles (
  user_id uuid primary key references public.profiles (id) on delete cascade,
  role text not null check (role in ('moderator', 'administrator')),
  granted_by uuid references public.profiles (id) on delete set null,
  granted_at timestamptz not null default now()
);

create table public.deletion_requests (
  user_id uuid primary key references public.profiles (id) on delete cascade,
  reason text check (char_length(reason) <= 500),
  requested_at timestamptz not null default now()
);

------------------------------------------------------------------ projects
create table public.projects (
  id uuid primary key default gen_random_uuid(),
  owner_id uuid not null references public.profiles (id) on delete cascade,
  slug text not null unique,
  state text not null default 'draft'
    check (state in ('draft', 'pending_review', 'published', 'rejected', 'archived')),
  published_version_id uuid,
  published_at timestamptz,
  -- Maintained by triggers; never written by the API role.
  vote_count int not null default 0 check (vote_count >= 0),
  comment_count int not null default 0 check (comment_count >= 0),
  review_count int not null default 0 check (review_count >= 0),
  rating_sum int not null default 0 check (rating_sum >= 0),
  view_count int not null default 0 check (view_count >= 0),
  search tsvector,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  check (state <> 'published' or (published_version_id is not null and published_at is not null))
);
create index projects_published_idx on public.projects (published_at desc, id) where state = 'published';
create index projects_top_idx on public.projects (vote_count desc, published_at) where state = 'published';
create index projects_owner_idx on public.projects (owner_id);
create index projects_search_idx on public.projects using gin (search) where state = 'published';

create table public.project_versions (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects (id) on delete cascade,
  version_no int not null check (version_no > 0),
  state text not null default 'draft'
    check (state in ('draft', 'pending', 'approved', 'rejected', 'superseded')),
  title text not null check (char_length(title) between 1 and 100),
  short_description text not null default '' check (char_length(short_description) <= 160),
  description_md text not null default '' check (char_length(description_md) <= 20000),
  primary_department_id uuid not null references public.departments (id),
  category_id uuid references public.categories (id),
  dev_status text check (dev_status in ('concept', 'in_development', 'prototype', 'completed', 'deployed')),
  project_type text not null default 'individual' check (project_type in ('individual', 'team')),
  started_on date,
  completed_on date,
  academic_year text check (academic_year ~ '^[0-9]{4}-[0-9]{4}$'),
  website_url text check (website_url ~* '^https?://' and char_length(website_url) <= 500),
  github_url text check (github_url ~* '^https?://' and char_length(github_url) <= 500),
  docs_url text check (docs_url ~* '^https?://' and char_length(docs_url) <= 500),
  download_url text check (download_url ~* '^https?://' and char_length(download_url) <= 500),
  other_url text check (other_url ~* '^https?://' and char_length(other_url) <= 500),
  youtube_id text check (youtube_id ~ '^[A-Za-z0-9_-]{11}$'),
  rejection_reason text check (char_length(rejection_reason) <= 1000),
  submitted_at timestamptz,
  reviewed_at timestamptz,
  reviewed_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (project_id, version_no),
  check (completed_on is null or started_on is null or completed_on >= started_on)
);
-- At most one version is being worked on at a time.
create unique index project_versions_working_idx on public.project_versions (project_id)
  where state in ('draft', 'pending', 'rejected');
create index project_versions_queue_idx on public.project_versions (submitted_at) where state = 'pending';
create index project_versions_category_idx on public.project_versions (category_id) where state = 'approved';

alter table public.projects add constraint projects_published_version_fk
  foreign key (published_version_id) references public.project_versions (id) on delete set null
  deferrable initially deferred;

create table public.project_members (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects (id) on delete cascade,
  user_id uuid not null references public.profiles (id) on delete cascade,
  role_title text not null check (char_length(role_title) between 2 and 60),
  status text not null default 'invited' check (status in ('invited', 'accepted', 'declined', 'removed')),
  can_edit boolean not null default false,
  invited_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  responded_at timestamptz,
  unique (project_id, user_id)
);
create index project_members_user_idx on public.project_members (user_id, status);

create table public.project_departments (
  project_id uuid not null references public.projects (id) on delete cascade,
  department_id uuid not null references public.departments (id),
  is_primary boolean not null default false,
  primary key (project_id, department_id)
);
create index project_departments_department_idx on public.project_departments (department_id);
create unique index project_departments_primary_idx on public.project_departments (project_id) where is_primary;

create table public.project_images (
  id uuid primary key default gen_random_uuid(),
  version_id uuid not null references public.project_versions (id) on delete cascade,
  storage_path text not null, -- shared by versions cloned from one another
  width int not null check (width > 0),
  height int not null check (height > 0),
  caption text check (char_length(caption) <= 200),
  alt_text text check (char_length(alt_text) <= 300),
  position int not null default 0,
  is_cover boolean not null default false,
  created_at timestamptz not null default now()
);
create index project_images_version_idx on public.project_images (version_id, position);
create index project_images_path_idx on public.project_images (storage_path);
create unique index project_images_cover_idx on public.project_images (version_id) where is_cover;

-- Objects nobody references any more; the API's maintenance job deletes them.
create table public.storage_garbage (
  storage_path text primary key,
  created_at timestamptz not null default now()
);

create table public.project_tags (
  version_id uuid not null references public.project_versions (id) on delete cascade,
  tag_id uuid not null references public.tags (id) on delete cascade,
  primary key (version_id, tag_id)
);
create index project_tags_tag_idx on public.project_tags (tag_id);

------------------------------------------------------------------ voting
-- One permanent row per (project, user). See docs/RULES.md for the lifecycle.
create table public.votes (
  project_id uuid not null references public.projects (id) on delete cascade,
  user_id uuid not null references public.profiles (id) on delete cascade,
  counted_at timestamptz not null default now(), -- first vote; immutable
  active boolean not null default true,          -- the voter's own choice
  suspended boolean not null default false,      -- the voter's account is suspended
  updated_at timestamptz not null default now(),
  primary key (project_id, user_id)
);
create index votes_period_idx on public.votes (counted_at) include (project_id) where active and not suspended;
create index votes_user_idx on public.votes (user_id);

create table public.vote_events (
  id bigint generated always as identity primary key,
  project_id uuid not null,
  user_id uuid not null,
  kind text not null check (kind in ('cast', 'withdrawn', 'reactivated', 'suspended', 'restored')),
  counts boolean not null, -- whether the vote counts from this event on
  created_at timestamptz not null default now(),
  foreign key (project_id, user_id) references public.votes (project_id, user_id) on delete cascade
);
create index vote_events_vote_idx on public.vote_events (project_id, user_id, id desc);

create table public.weekly_leaderboards (
  week_start date primary key, -- Monday, Asia/Manila
  starts_at timestamptz not null,
  ends_at timestamptz not null,
  archived_at timestamptz not null default now()
);

create table public.weekly_leaderboard_results (
  id uuid primary key default gen_random_uuid(),
  week_start date not null references public.weekly_leaderboards (week_start) on delete cascade,
  rank int not null check (rank > 0),
  project_id uuid references public.projects (id) on delete set null,
  project_title text not null,
  creator_name text not null,
  department_id uuid references public.departments (id),
  category_id uuid references public.categories (id),
  votes int not null check (votes > 0),
  total_votes int not null,
  unique (week_start, rank),
  unique (week_start, project_id)
);
create index weekly_results_project_idx on public.weekly_leaderboard_results (project_id);

------------------------------------------------------------------ community
create table public.comments (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects (id) on delete cascade,
  author_id uuid references public.profiles (id) on delete set null,
  parent_id uuid references public.comments (id) on delete cascade,
  body text not null check (char_length(body) <= 2000),
  helpful_count int not null default 0 check (helpful_count >= 0),
  edited_at timestamptz,
  deleted_at timestamptz,
  created_at timestamptz not null default now(),
  check (deleted_at is not null or char_length(btrim(body)) > 0)
);
create index comments_thread_idx on public.comments (project_id, created_at desc) where parent_id is null;
create index comments_replies_idx on public.comments (parent_id, created_at) where parent_id is not null;
create index comments_author_idx on public.comments (author_id, created_at desc);

create table public.comment_votes (
  comment_id uuid not null references public.comments (id) on delete cascade,
  user_id uuid not null references public.profiles (id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (comment_id, user_id)
);
create index comment_votes_user_idx on public.comment_votes (user_id);

create table public.reviews (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects (id) on delete cascade,
  reviewer_id uuid not null references public.profiles (id) on delete cascade,
  rating smallint not null check (rating between 1 and 5),
  body text not null check (char_length(btrim(body)) between 10 and 3000),
  hidden_at timestamptz, -- removed by a moderator; the row stays so it cannot be resubmitted
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (project_id, reviewer_id)
);
create index reviews_reviewer_idx on public.reviews (reviewer_id);

create table public.bookmarks (
  user_id uuid not null references public.profiles (id) on delete cascade,
  project_id uuid not null references public.projects (id) on delete cascade,
  created_at timestamptz not null default now(),
  primary key (user_id, project_id)
);
create index bookmarks_project_idx on public.bookmarks (project_id);

create table public.notifications (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references public.profiles (id) on delete cascade,
  kind text not null check (kind in ('project_approved', 'project_rejected', 'comment', 'reply', 'review',
    'invitation', 'invitation_accepted', 'leaderboard', 'verification')),
  project_id uuid references public.projects (id) on delete cascade,
  actor_id uuid references public.profiles (id) on delete set null,
  data jsonb not null default '{}',
  read_at timestamptz,
  created_at timestamptz not null default now()
);
create index notifications_inbox_idx on public.notifications (user_id, created_at desc);
create index notifications_unread_idx on public.notifications (user_id) where read_at is null;

-- A row means the user switched that kind off.
create table public.notification_mutes (
  user_id uuid not null references public.profiles (id) on delete cascade,
  kind text not null,
  primary key (user_id, kind)
);

------------------------------------------------------------------ operations
create table public.reports (
  id uuid primary key default gen_random_uuid(),
  reporter_id uuid references public.profiles (id) on delete set null,
  target_type text not null check (target_type in ('project', 'comment', 'review')),
  target_id uuid not null,
  project_id uuid references public.projects (id) on delete cascade,
  reason text not null check (reason in ('spam', 'harassment', 'inappropriate', 'plagiarism', 'privacy', 'other')),
  details text check (char_length(details) <= 1000),
  status text not null default 'open' check (status in ('open', 'resolved', 'dismissed')),
  resolution_note text check (char_length(resolution_note) <= 500),
  resolved_by uuid references public.profiles (id) on delete set null,
  resolved_at timestamptz,
  created_at timestamptz not null default now()
);
create unique index reports_once_idx on public.reports (reporter_id, target_type, target_id) where status = 'open';
create index reports_queue_idx on public.reports (status, created_at);

-- One row per visitor per day. viewer_key is a keyed hash, never a raw address.
create table public.project_views (
  project_id uuid not null references public.projects (id) on delete cascade,
  viewed_on date not null,
  viewer_key text not null,
  primary key (project_id, viewed_on, viewer_key)
);
create index project_views_day_idx on public.project_views (viewed_on);

create table public.featured_projects (
  id uuid primary key default gen_random_uuid(),
  project_id uuid not null references public.projects (id) on delete cascade,
  featured_by uuid references public.profiles (id) on delete set null,
  created_at timestamptz not null default now(),
  ended_at timestamptz
);
create unique index featured_projects_current_idx on public.featured_projects ((true)) where ended_at is null;

create table public.audit_logs (
  id bigint generated always as identity primary key,
  actor_id uuid references public.profiles (id) on delete set null,
  action text not null,
  target_type text not null,
  target_id text,
  meta jsonb not null default '{}',
  created_at timestamptz not null default now()
);
create index audit_logs_created_idx on public.audit_logs (created_at desc);

------------------------------------------------------------------ reference data (real, not demo)
insert into public.departments (name, abbr, slug, color, icon, sort_order) values
  ('Computer Engineering', 'CPE', 'computer-engineering', '#1d4ed8', 'cpu', 1),
  ('Electrical Engineering', 'EE', 'electrical-engineering', '#a16207', 'zap', 2),
  ('Geodetic Engineering', 'GE', 'geodetic-engineering', '#4d7c0f', 'map', 3),
  ('Civil Engineering', 'CE', 'civil-engineering', '#9a3412', 'building-2', 4),
  ('Aircraft Maintenance Technology', 'AMT', 'aircraft-maintenance-technology', '#0e7490', 'plane', 5),
  ('Computer Science', 'CS', 'computer-science', '#6d28d9', 'code', 6),
  ('Mechanical Engineering', 'ME', 'mechanical-engineering', '#475569', 'cog', 7),
  ('Fine Arts', 'FA', 'fine-arts', '#be185d', 'palette', 8),
  ('Architecture', 'ARCH', 'architecture', '#047857', 'drafting-compass', 9);

insert into public.categories (name, slug, sort_order)
select name, trim(both '-' from regexp_replace(lower(name), '[^a-z0-9]+', '-', 'g')), ord
from unnest(array['Web Application', 'Mobile Application', 'Desktop Application', 'Hardware', 'IoT', 'Robotics',
  'Artificial Intelligence', 'Game Development', 'Embedded System', 'Engineering Design', 'Architecture',
  'Fine Arts and Design', 'Research', 'Other']) with ordinality t (name, ord);

insert into public.tags (name, slug)
select name, trim(both '-' from regexp_replace(lower(name), '[^a-z0-9]+', '-', 'g'))
from unnest(array['ESP32', 'Arduino', 'Rust', 'Svelte', 'Laravel', 'Python', 'Artificial Intelligence',
  'Machine Learning', 'AutoCAD', 'SolidWorks', 'Robotics', 'IoT', 'Embedded Systems', 'Sustainability']) name;

-- Private bucket: every read and write goes through the API, which authorises it.
insert into storage.buckets (id, name, public, file_size_limit, allowed_mime_types)
values ('ubuild-media', 'ubuild-media', false, 10485760, array['image/webp'])
on conflict (id) do nothing;
