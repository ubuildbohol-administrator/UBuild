-- More places to link from a profile. The API checks that each address is on the right site.
alter table public.profiles
  add column facebook_url text check (facebook_url ~ '^https://' and char_length(facebook_url) <= 300),
  add column instagram_url text check (instagram_url ~ '^https://' and char_length(instagram_url) <= 300),
  add column tiktok_url text check (tiktok_url ~ '^https://' and char_length(tiktok_url) <= 300),
  add column youtube_url text check (youtube_url ~ '^https://' and char_length(youtube_url) <= 300),
  add column x_url text check (x_url ~ '^https://' and char_length(x_url) <= 300);
grant update (facebook_url, instagram_url, tiktok_url, youtube_url, x_url) on public.profiles to ubuild_api;
