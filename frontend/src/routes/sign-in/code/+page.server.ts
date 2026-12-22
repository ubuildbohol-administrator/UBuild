import { text } from '#lib/server/api.ts';
import { sendCode, useCode } from '#lib/server/code.ts';
import { safeNext } from '#lib/server/guard.ts';
import { forgive, tooMany } from '#lib/server/throttle.ts';
import { fail, redirect, type RequestEvent } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

/** Set by the sign-in page once the password was right. Without it there is nothing to confirm. */
function pending(event: RequestEvent) {
	return event.cookies.get('ubuild-code') ?? redirect(303, '/sign-in');
}

export const load: PageServerLoad = (event) => {
	const wait = event.url.searchParams.get('wait');
	return { email: pending(event), wait: Math.min(Math.max(Math.trunc(Number(wait)) || 0, 0), 120), full: wait === '0' };
};

export const actions: Actions = {
	enter: async (event) => {
		const email = pending(event);
		const refuse = (status: number, message: string) => fail(status, { message, fields: { code: message } });
		const code = text(await event.request.formData(), 'code');
		if (!code) return refuse(400, 'Enter the code from the email.');
		if (tooMany(`code ${email}`, 6)) return refuse(429, 'Too many attempts. Wait 10 minutes and try again.');
		const problem = await useCode(event, email, code);
		if (problem) return refuse(400, problem);
		forgive(`code ${email}`);
		event.cookies.delete('ubuild-code', { path: '/sign-in' });
		redirect(303, safeNext(event.url.searchParams.get('next')));
	},
	again: async (event) => {
		const email = pending(event);
		if (tooMany(`send ${email}`, 3)) return fail(429, { message: 'We sent several codes already. Wait 10 minutes and try again.', fields: {} });
		const problem = await sendCode(event, email);
		return problem ? fail(503, { message: problem.message, fields: {} }) : { success: true as const };
	}
};
