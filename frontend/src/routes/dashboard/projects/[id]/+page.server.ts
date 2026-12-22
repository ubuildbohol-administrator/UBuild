import { act, get } from '#lib/server/api.ts';
import type { Meta, MyProject, ProjectEditor } from '#lib/types.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [editor, meta, mine] = await Promise.all([
		get<ProjectEditor>(event, `/projects/${encodeURIComponent(event.params.id)}/draft`),
		get<Meta>(event, '/meta', { anonymous: true }),
		get<MyProject[]>(event, '/me/projects')
	]);
	return { editor, meta, summary: mine.find((p) => p.id === editor.id) ?? null };
};

const path = (event: { params: { id: string } }) => `/projects/${encodeURIComponent(event.params.id)}`;
export const actions: Actions = {
	revise: (event) => act(event, 'POST', `${path(event)}/revision`),
	withdraw: (event) => act(event, 'DELETE', `${path(event)}/submission`),
	archive: (event) => act(event, 'PUT', `${path(event)}/archive`, { archived: true }),
	restore: (event) => act(event, 'PUT', `${path(event)}/archive`, { archived: false }),
	delete: async (event) => {
		const result = await act(event, 'DELETE', `${path(event)}/draft`);
		if ('success' in result) redirect(303, '/dashboard/projects');
		return result;
	},
	leave: async (event) => {
		const member = (await event.request.formData()).get('member');
		const result = await act(event, 'DELETE', `/members/${encodeURIComponent(String(member))}`);
		if ('success' in result) redirect(303, '/dashboard/projects');
		return result;
	}
};
