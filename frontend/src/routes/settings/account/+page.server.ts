import { act, get, text } from '#lib/server/api.ts';
import { sendCode, useCode } from '#lib/server/code.ts';
import { myEmail, requireUser } from '#lib/server/guard.ts';
import { checkNewPassword, setPassword, withPassword } from '#lib/server/password.ts';
import { tooMany } from '#lib/server/throttle.ts';
import type { Session } from '#lib/types.ts';
import { fail, redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [mutes, sessions] = await Promise.all([get<string[]>(event, '/me/notification-mutes'), get<Session[]>(event, '/me/sessions')]);
	return { mutes, sessions: sessions.sort((a, b) => Number(b.current) - Number(a.current)) };
};

const refuse = (fields: Record<string, string>) => fail(400, { message: 'Check the highlighted fields.', fields });
const WAIT = 'Too many attempts. Wait 10 minutes and try again.';
const WRONG = 'This is not your current password.';

export const actions: Actions = {
	password: async (event) => {
		const me = await requireUser(event);
		const form = await event.request.formData();
		const checked = checkNewPassword(form);
		if (checked.password === undefined) return refuse(checked.fields);
		if (tooMany(`password ${me.person.id}`, 5)) return refuse({ current: WAIT });
		// Someone who finds an unlocked computer must not be able to take the account over.
		const fresh = await withPassword(await myEmail(event), form.get('current'));
		if (!fresh) return refuse({ current: WRONG });
		const failure = await setPassword(fresh, checked.password);
		await fresh.auth.signOut({ scope: 'local' });
		if (failure) return failure;
		// Supabase ended every session but the one that made the change, so this browser signs in again too.
		await event.locals.supabase.auth.signOut({ scope: 'local' });
		redirect(303, '/sign-in?changed&next=/settings/account');
	},
	sendCode: async (event) => {
		const me = await requireUser(event);
		if (tooMany(`send ${me.person.id}`, 3)) return fail(429, { message: 'We sent several codes already. Wait 10 minutes and try again.', fields: {} });
		const problem = await sendCode(event, await myEmail(event));
		return problem ? fail(503, { message: problem.message, fields: {} }) : { success: true as const, codeSent: true };
	},
	twoStepOn: async (event) => {
		const me = await requireUser(event);
		if (tooMany(`code ${me.person.id}`, 6)) return refuse({ code: WAIT });
		const problem = await useCode(event, await myEmail(event), text(await event.request.formData(), 'code') ?? '');
		return problem ? refuse({ code: problem }) : act(event, 'PUT', '/me/two-step', { on: true });
	},
	twoStepOff: async (event) => {
		const me = await requireUser(event);
		if (tooMany(`password ${me.person.id}`, 5)) return refuse({ current: WAIT });
		const fresh = await withPassword(await myEmail(event), (await event.request.formData()).get('current'));
		if (!fresh) return refuse({ current: WRONG });
		await fresh.auth.signOut({ scope: 'local' });
		return act(event, 'PUT', '/me/two-step', { on: false });
	},
	signOut: async (event) => {
		const id = text(await event.request.formData(), 'id');
		return act(event, 'DELETE', `/me/sessions${id ? `/${encodeURIComponent(id)}` : ''}`);
	},
	notify: async (event) => {
		const form = await event.request.formData();
		const kinds = form.getAll('kind').map(String);
		// Only this group changes; what was chosen for the others stays.
		const others = (await get<string[]>(event, '/me/notification-mutes')).filter((k) => !kinds.includes(k));
		return act(event, 'PUT', '/me/notification-mutes', form.has('off') ? [...others, ...kinds] : others);
	},
	requestDeletion: async (event) => act(event, 'POST', '/me/deletion-request', { reason: text(await event.request.formData(), 'reason') }),
	cancelDeletion: (event) => act(event, 'DELETE', '/me/deletion-request')
};
