import { get, list } from '#lib/server/api.ts';
import type { Meta, ProjectCard } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

const ALLOWED = ['q', 'department', 'category', 'status', 'type', 'tags', 'sort', 'page'];

export const load: PageServerLoad = async (event) => {
	const search = new URLSearchParams([...event.url.searchParams].filter(([key, value]) => ALLOWED.includes(key) && value));
	const [meta, results] = await Promise.all([
		get<Meta>(event, '/meta', { anonymous: true }),
		list<ProjectCard[]>(event, `/projects?${search}`, { anonymous: true })
	]);
	return { filters: meta, projects: results.data, paging: results.meta };
};
