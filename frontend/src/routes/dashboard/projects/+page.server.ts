import { get } from '#lib/server/api.ts';
import type { MyProject } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ projects: await get<MyProject[]>(event, '/me/projects') });
