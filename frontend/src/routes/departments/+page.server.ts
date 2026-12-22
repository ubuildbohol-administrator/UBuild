import { get } from '#lib/server/api.ts';
import type { Meta } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ departments: (await get<Meta>(event, '/meta', { anonymous: true })).departments });
