import { act, get } from '#lib/server/api.ts';
import { requireOwner } from '#lib/server/guard.ts';
import type { Senate } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireOwner(event);
	return { senate: await get<Senate>(event, '/senate') };
};
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		return act(event, 'PUT', `/admin/senators/${encodeURIComponent(String(form.get('person')))}`, { seated: form.get('seated') === 'yes' });
	}
};
