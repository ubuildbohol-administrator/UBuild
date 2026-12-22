import { get } from '#lib/server/api.ts';
import type { Home } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ home: await get<Home>(event, '/home', { anonymous: true }) });
