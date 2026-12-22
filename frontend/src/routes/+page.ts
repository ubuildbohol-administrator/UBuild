import { get } from '#lib/public.ts';
import type { Home } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ home: await get<Home>(event, '/home') });
