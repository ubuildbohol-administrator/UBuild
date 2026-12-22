import { act, get, text } from '#lib/server/api.ts';
import { requireAdmin } from '#lib/server/guard.ts';
import type { PostEditor } from '#lib/types.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

const path = (event: { params: { id: string } }) => `/admin/posts/${encodeURIComponent(event.params.id)}`;
export const load: PageServerLoad = async (event) => {
	await requireAdmin(event);
	return { post: await get<PostEditor>(event, path(event)) };
};
export const actions: Actions = {
	save: async (event) => {
		const form = await event.request.formData();
		const input = { title: text(form, 'title') ?? '', excerpt: text(form, 'excerpt') ?? '', body_md: text(form, 'body_md') ?? '', published: form.get('published') === 'yes' };
		return act(event, 'PUT', path(event), input, input);
	},
	delete: async (event) => {
		const result = await act(event, 'DELETE', path(event));
		if ('success' in result) redirect(303, '/admin/blog');
		return result;
	}
};
