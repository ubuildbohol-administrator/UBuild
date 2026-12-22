import { act, list, query } from '#lib/server/api.ts';
import type { Notification } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const result = await list<Notification[]>(event, query('/me/notifications', { page: event.url.searchParams.get('page') }));
	return { items: result.data, paging: result.meta };
};
export const actions: Actions = {
	default: async (event) => act(event, 'POST', '/me/notifications/read', { id: (await event.request.formData()).get('id') || null })
};
