import { act, get, text } from '#lib/server/api.ts';
import type { Meta, Preview } from '#lib/types.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [preview, meta] = await Promise.all([get<Preview>(event, `/projects/${encodeURIComponent(event.params.id)}/preview`), get<Meta>(event, '/meta', { anonymous: true })]);
	return { preview, meta };
};
const verdict = (approve: boolean) => async (event: Parameters<Actions[string]>[0]) => {
	const note = text(await event.request.formData(), 'note');
	const result = await act(event, 'POST', `/admin/projects/${encodeURIComponent(event.params.id)}/verdict`, { approve, note });
	if ('success' in result) redirect(303, '/admin/projects');
	return result;
};
export const actions: Actions = { approve: verdict(true), reject: verdict(false) };
