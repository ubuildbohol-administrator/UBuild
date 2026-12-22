import { get } from '#lib/server/api.ts';
import type { Profile } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ profile: await get<Profile>(event, `/users/${encodeURIComponent(event.params.handle)}`, { anonymous: true }) });
