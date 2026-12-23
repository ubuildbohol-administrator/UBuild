import { act, list, query } from '#lib/server/api.ts';
import type { AdminProject } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const projects = await list<AdminProject[]>(event, query('/admin/projects', { q: p.get('q'), status: p.get('status'), page: p.get('page') }));
	return { projects: projects.data, paging: projects.meta };
};
export const actions: Actions = {
	feature: async (event) => {
		const form = await event.request.formData();
		return act(event, 'PUT', '/admin/featured', { project_id: form.get('project'), featured: form.get('featured') === 'yes' });
	},
	archive: async (event) => {
		const form = await event.request.formData();
		return act(event, 'PUT', `/projects/${encodeURIComponent(String(form.get('project')))}/archive`, { archived: form.get('archived') === 'yes' });
	}
};
