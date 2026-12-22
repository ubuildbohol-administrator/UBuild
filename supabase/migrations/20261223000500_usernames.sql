-- People can choose their own username. The API checks length and reserved words; the column keeps its format and uniqueness checks.
grant update (handle) on public.profiles to ubuild_api;
