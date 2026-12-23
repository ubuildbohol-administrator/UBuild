import { error } from '@sveltejs/kit';
import { act } from '#lib/server/api.ts';
import { remember } from '#lib/server/season.ts';
import { isSeason } from '#lib/seasons.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ parent }) => {
	if ((await parent()).me.role !== 'administrator') error(403, 'Only administrators can do that.');
};
export const actions: Actions = {
	default: async (event) => {
		const theme = (await event.request.formData()).get('theme');
		const result = await act(event, 'PUT', '/admin/site', { theme });
		if ('success' in result && isSeason(theme)) remember(theme);
		return result;
	}
};
