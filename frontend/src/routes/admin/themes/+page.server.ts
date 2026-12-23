import { act, get } from '#lib/server/api.ts';
import { requireOwner } from '#lib/server/guard.ts';
import { remember } from '#lib/server/season.ts';
import { isSeason } from '#lib/seasons.ts';
import type { Site } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireOwner(event);
	// This page must show the real one, not what this server remembers.
	const { theme } = await get<Site>(event, '/site', { anonymous: true });
	if (isSeason(theme)) remember(theme);
	return { season: isSeason(theme) ? theme : ('none' as const) };
};
export const actions: Actions = {
	default: async (event) => {
		const theme = (await event.request.formData()).get('theme');
		const result = await act(event, 'PUT', '/admin/site', { theme });
		if ('success' in result && isSeason(theme)) remember(theme);
		return result;
	}
};
