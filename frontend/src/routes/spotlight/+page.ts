import { get } from '#lib/public.ts';
import type { ProjectCard } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ projects: await get<ProjectCard[]>(event, '/spotlight') });
