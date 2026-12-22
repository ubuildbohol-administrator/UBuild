import { act, get } from '#lib/server/api.ts';
import type { Invitation } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ invitations: await get<Invitation[]>(event, '/me/invitations') });
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		return act(event, 'POST', `/me/invitations/${encodeURIComponent(String(form.get('id')))}`, { accept: form.get('accept') === 'yes' });
	}
};
