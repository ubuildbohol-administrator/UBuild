import { act, get, list, query } from '#lib/server/api.ts';
import type { AdminProject, QueueItem } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const [queue, projects] = await Promise.all([
		get<QueueItem[]>(event, '/admin/queue'),
		list<AdminProject[]>(event, query('/admin/projects', { q: p.get('q'), status: p.get('status'), page: p.get('page') }))
	]);
	return { queue, projects: projects.data, paging: projects.meta };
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
