import { list, query } from '#lib/server/api.ts';
import type { ProjectCard } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const result = await list<ProjectCard[]>(event, query('/me/bookmarks', { page: event.url.searchParams.get('page') }));
	return { projects: result.data, paging: result.meta };
};
