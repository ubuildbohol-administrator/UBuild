import { act, get, list, query, text } from '#lib/server/api.ts';
import { requireAdmin } from '#lib/server/guard.ts';
import type { AdminIdentity, AdminUser } from '#lib/types.ts';
import { redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireAdmin(event);
	const user = await get<AdminIdentity>(event, `/admin/users/${encodeURIComponent(event.params.id)}`);
	const waiting = await list<AdminUser[]>(event, query('/admin/users', { status: 'deletion', q: user.person.name }));
	return { user, wants_deletion: waiting.data.some((u) => u.person.id === user.person.id) };
};

const path = (event: { params: { id: string } }) => `/admin/users/${encodeURIComponent(event.params.id)}`;
export const actions: Actions = {
	verify: (event) => act(event, 'POST', `${path(event)}/verification`, { approve: true, note: null }),
	reject: async (event) => {
		const form = await event.request.formData();
		return act(event, 'POST', `${path(event)}/verification`, { approve: false, note: text(form, 'note'), release_student_id: form.has('release_student_id') });
	},
	role: async (event) => act(event, 'PUT', `${path(event)}/role`, { role: text(await event.request.formData(), 'role') ?? '' }),
	founder: async (event) => act(event, 'PUT', `${path(event)}/founder`, { founder: (await event.request.formData()).has('founder') }),
	suspend: async (event) => act(event, 'PUT', `${path(event)}/suspension`, { suspended: true, reason: text(await event.request.formData(), 'reason') }),
	reinstate: (event) => act(event, 'PUT', `${path(event)}/suspension`, { suspended: false, reason: null }),
	delete: async (event) => {
		const result = await act(event, 'DELETE', path(event));
		if ('success' in result) redirect(303, '/admin/users?status=deletion');
		return result;
	}
};
