import { act, call, list, query, refuse, text } from '#lib/server/api.ts';
import type { Report } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const result = await list<Report[]>(event, query('/admin/reports', { status: p.get('status'), page: p.get('page') }));
	return { reports: result.data, paging: result.meta };
};
export const actions: Actions = {
	close: async (event) => {
		const form = await event.request.formData();
		return act(event, 'POST', `/admin/reports/${encodeURIComponent(String(form.get('id')))}`, { status: form.get('status'), note: text(form, 'note') });
	},
	// Takes the reported content down and closes the report in one step.
	remove: async (event) => {
		const form = await event.request.formData();
		const kind = String(form.get('kind'));
		const target = encodeURIComponent(String(form.get('target')));
		const note = text(form, 'note');
		const removed = await (kind === 'project' ? call(event, 'PUT', `/projects/${target}/archive`, { archived: true }) : call(event, 'POST', `/admin/content/${encodeURIComponent(kind)}/${target}/removal`, { reason: note }));
		if (!removed.ok && removed.error.code !== 'target_not_found') return refuse(removed);
		return act(event, 'POST', `/admin/reports/${encodeURIComponent(String(form.get('id')))}`, { status: 'resolved', note });
	}
};
