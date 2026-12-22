import { text } from '#lib/server/api.ts';
import { safeNext } from '#lib/server/guard.ts';
import { forgive, tooMany } from '#lib/server/throttle.ts';
import { fail, redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (await locals.me()) redirect(303, safeNext(url.searchParams.get('next')));
	return { problem: url.searchParams.has('expired') ? 'This link has expired or was already used. Sign in, or ask for a new link.' : null };
};

export const actions: Actions = {
	default: async ({ request, locals, url, getClientAddress }) => {
		const form = await request.formData();
		const email = (text(form, 'email') ?? '').toLowerCase();
		const password = form.get('password');
		const refuse = (status: number, message: string) => fail(status, { message, values: { email } });
		if (!email || typeof password !== 'string' || !password) return refuse(400, 'Enter your email and password.');
		const key = `${getClientAddress()} ${email}`;
		if (tooMany(key)) return refuse(429, 'Too many attempts. Wait 10 minutes and try again.');
		const { error } = await locals.supabase.auth.signInWithPassword({ email, password });
		if (error) {
			if (error.code === 'email_not_confirmed') return refuse(403, 'Confirm your email first. We sent you a link when you registered.');
			if ((error.status ?? 500) >= 500 || !error.status) return refuse(503, 'Signing in is not possible right now. Please try again in a moment.');
			if (error.status === 429) return refuse(429, 'Too many attempts. Wait a few minutes and try again.');
			return refuse(400, 'The email or password is not right.');
		}
		forgive(key);
		redirect(303, safeNext(url.searchParams.get('next')));
	}
};
