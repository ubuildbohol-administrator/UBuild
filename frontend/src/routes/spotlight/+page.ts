import { get } from '#lib/public.ts';
import type { Spotlight } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ spotlight: await get<Spotlight>(event, '/spotlight') });
