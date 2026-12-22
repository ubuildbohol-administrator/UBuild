import { call, list, query, refuse, text } from '#lib/server/api.ts';
import { requireAdmin } from '#lib/server/guard.ts';
import type { PostCard } from '#lib/types.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireAdmin(event);
	const { data, meta } = await list<PostCard[]>(event, query('/admin/posts', { page: event.url.searchParams.get('page') }));
	return { posts: data, paging: meta };
};
export const actions: Actions = {
	default: async (event) => {
		const input = { title: text(await event.request.formData(), 'title') ?? '' };
		const result = await call<{ id: string }>(event, 'POST', '/admin/posts', input);
		if (!result.ok) return refuse(result, input);
		redirect(303, `/admin/blog/${result.data.id}`);
	}
};
