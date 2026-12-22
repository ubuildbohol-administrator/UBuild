import { get } from '#lib/public.ts';
import type { Profile } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ profile: await get<Profile>(event, `/users/${encodeURIComponent(event.params.handle)}`) });
