import { get, list, query } from '#lib/public.ts';
import type { FoundPerson, Meta, ProjectCard } from '#lib/types.ts';
import type { PageLoad } from './$types';

const ALLOWED = ['q', 'department', 'category', 'status', 'type', 'tags', 'sort', 'page'];

export const load: PageLoad = async (event) => {
	const search = new URLSearchParams([...event.url.searchParams].filter(([key, value]) => ALLOWED.includes(key) && value));
	const q = search.get('q')?.trim() ?? '';
	const [meta, results, people] = await Promise.all([
		get<Meta>(event, '/meta'),
		list<ProjectCard[]>(event, `/projects?${search}`),
		// People come along on the first page of a search; if that part fails, the projects still show.
		q.length > 1 && !search.has('page') ? list<FoundPerson[]>(event, query('/people', { q })).catch(() => null) : null
	]);
	return { filters: meta, projects: results.data, paging: results.meta, people };
};
