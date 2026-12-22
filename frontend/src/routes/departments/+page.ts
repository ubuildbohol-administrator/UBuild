import { get } from '#lib/public.ts';
import type { Meta } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ departments: (await get<Meta>(event, '/meta')).departments });
