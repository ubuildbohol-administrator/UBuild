import { act, get } from '#lib/server/api.ts';
import { requireOwner } from '#lib/server/guard.ts';
import type { Site } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

/** Where a reminder lands so the site can be reopened even from an inbox. */
const RECOVERY_EMAIL = 'ubuild.bohol@gmail.com';

export const load: PageServerLoad = async (event) => {
	await requireOwner(event);
	// Show the real state, not what this server last remembered.
	const { maintenance } = await get<Site>(event, '/site', { anonymous: true });
	return { on: maintenance };
};

export const actions: Actions = {
	default: async (event) => {
		const on = (await event.request.formData()).get('on') === 'true';
		const result = await act(event, 'PUT', '/admin/maintenance', { on });
		if ('success' in result && on) {
			// Best effort: a sign-in link straight to this page, so the site can be reopened from the inbox. A failure here
			// (e.g. the hourly email limit) must not undo the switch, so it is only logged.
			const { error } = await event.locals.supabase.auth.signInWithOtp({
				email: RECOVERY_EMAIL,
				options: { shouldCreateUser: false, emailRedirectTo: `${event.url.origin}/admin/maintenance` }
			});
			if (error) console.error('Maintenance reminder was not sent', error.code);
		}
		return result;
	}
};
