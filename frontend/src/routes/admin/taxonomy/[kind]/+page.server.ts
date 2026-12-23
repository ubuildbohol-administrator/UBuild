import { act, list, query, text } from '#lib/server/api.ts';
import { requireOwner } from '#lib/server/guard.ts';
import type { TaxonomyItem } from '#lib/types.ts';
import { error } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

const TITLES: Record<string, string> = { departments: 'Departments', categories: 'Categories', tags: 'Tags' };

export const load: PageServerLoad = async (event) => {
	await requireOwner(event);
	const { kind } = event.params;
	const title = TITLES[kind];
	if (!title) error(404, 'This page does not exist.');
	const p = event.url.searchParams;
	const result = await list<TaxonomyItem[]>(event, query(`/admin/taxonomy/${kind}`, { q: p.get('q'), page: p.get('page') }));
	return { kind, title, items: result.data, paging: result.meta };
};
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		const id = text(form, 'id');
		const item = { name: text(form, 'name') ?? '', abbr: text(form, 'abbr'), color: text(form, 'color')?.toLowerCase(), icon: text(form, 'icon'), sort_order: Number(form.get('sort_order')) || 0, is_active: form.has('is_active') };
		const path = `/admin/taxonomy/${encodeURIComponent(event.params.kind)}`;
		return act(event, id ? 'PUT' : 'POST', id ? `${path}/${encodeURIComponent(id)}` : path, item, item);
	}
};
