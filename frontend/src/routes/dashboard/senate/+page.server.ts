import { act, get, list, query } from '#lib/server/api.ts';
import type { ProjectCard, Senate } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const [senate, projects] = await Promise.all([
		get<Senate>(event, '/senate'),
		list<ProjectCard[]>(event, query('/projects', { q: p.get('q'), page: p.get('page') }), { anonymous: true })
	]);
	return { senate, projects: projects.data, paging: projects.meta };
};
export const actions: Actions = {
	default: async (event) => act(event, 'PUT', '/senate/vote', { project_id: (await event.request.formData()).get('project') })
};
