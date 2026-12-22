import { call, refuse, text } from '#lib/server/api.ts';
import { requireUser } from '#lib/server/guard.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => void (await requireUser(event));
export const actions: Actions = {
	default: async (event) => {
		await requireUser(event);
		const title = text(await event.request.formData(), 'title') ?? '';
		const result = await call<{ id: string }>(event, 'POST', '/projects', { title });
		if (!result.ok) return refuse(result, { title });
		redirect(303, `/dashboard/projects/${result.data.id}`);
	}
};
