import { act, get, text } from '#lib/server/api.ts';
import { requireUser } from '#lib/server/guard.ts';
import { checkNewPassword, setPassword } from '#lib/server/password.ts';
import { tooMany } from '#lib/server/throttle.ts';
import { fail } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [mutes, { data }] = await Promise.all([get<string[]>(event, '/me/notification-mutes'), event.locals.supabase.auth.getUser()]);
	return { mutes, email: data.user?.email ?? '' };
};

export const actions: Actions = {
	password: async (event) => {
		const me = await requireUser(event);
		const form = await event.request.formData();
		const refuse = (fields: Record<string, string>) => fail(400, { message: 'Check the highlighted fields.', fields });
		const checked = checkNewPassword(form);
		if (checked.password === undefined) return refuse(checked.fields);
		if (tooMany(`password ${me.person.id}`, 5)) return refuse({ current: 'Too many attempts. Wait 10 minutes and try again.' });
		// Someone who finds an unlocked computer must not be able to take the account over.
		const { data } = await event.locals.supabase.auth.getUser();
		const { error } = await event.locals.supabase.auth.signInWithPassword({ email: data.user?.email ?? '', password: String(form.get('current') ?? '') });
		if (error) return refuse({ current: 'This is not your current password.' });
		return (await setPassword(event, checked.password)) ?? { success: true as const };
	},
	notifications: async (event) => {
		const form = await event.request.formData();
		const wanted = form.getAll('kind').map(String);
		return act(event, 'PUT', '/me/notification-mutes', form.getAll('known').map(String).filter((k) => !wanted.includes(k)));
	},
	requestDeletion: async (event) => act(event, 'POST', '/me/deletion-request', { reason: text(await event.request.formData(), 'reason') }),
	cancelDeletion: (event) => act(event, 'DELETE', '/me/deletion-request')
};
