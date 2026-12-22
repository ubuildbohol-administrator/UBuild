import { act, list, query, text } from '#lib/server/api.ts';
import type { ContentItem } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const result = await list<ContentItem[]>(event, query('/admin/content', { kind: p.get('kind'), page: p.get('page') }));
	return { items: result.data, paging: result.meta };
};
export const actions: Actions = {
	remove: async (event) => {
		const form = await event.request.formData();
		return act(event, 'POST', `/admin/content/${encodeURIComponent(String(form.get('kind')))}/${encodeURIComponent(String(form.get('id')))}/removal`, { reason: text(form, 'reason') });
	}
};
