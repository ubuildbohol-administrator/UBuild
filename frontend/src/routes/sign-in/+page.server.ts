import { call, text } from '#lib/server/api.ts';
import { sendCode } from '#lib/server/code.ts';
import { safeNext } from '#lib/server/guard.ts';
import { forgive, tooMany } from '#lib/server/throttle.ts';
import { fail, redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, url }) => {
	if (await locals.me()) redirect(303, safeNext(url.searchParams.get('next')));
	return { changed: url.searchParams.has('changed'), problem: url.searchParams.has('expired') ? 'This link has expired or was already used. Sign in, or ask for a new link.' : null };
};

export const actions: Actions = {
	default: async (event) => {
		const { request, locals, url, cookies, getClientAddress } = event;
		const form = await request.formData();
		const email = (text(form, 'email') ?? '').toLowerCase();
		const password = form.get('password');
		const refuse = (status: number, message: string) => fail(status, { message, values: { email } });
		if (!email || typeof password !== 'string' || !password) return refuse(400, 'Enter your email and password.');
		const key = `${getClientAddress()} ${email}`;
		if (tooMany(key)) return refuse(429, 'Too many attempts. Wait 10 minutes and try again.');
		const { data, error } = await locals.supabase.auth.signInWithPassword({ email, password });
		if (error) {
			if (error.code === 'email_not_confirmed') return refuse(403, 'Confirm your email first. We sent you a link when you registered.');
			if ((error.status ?? 500) >= 500 || !error.status) return refuse(503, 'Signing in is not possible right now. Please try again in a moment.');
			if (error.status === 429) return refuse(429, 'Too many attempts. Wait a few minutes and try again.');
			return refuse(400, 'The email or password is not right.');
		}
		forgive(key);
		const token = data.session.access_token;
		locals.token = async () => token;
		const me = await call(event, 'GET', '/me');
		if (!me.ok && me.error.code === 'code_required') {
			// The password alone opens nothing. The code starts a session of its own.
			await locals.supabase.auth.signOut({ scope: 'local' });
			const problem = await sendCode(event, email);
			if (problem && problem.wait === undefined) return refuse(503, problem.message);
			cookies.set('ubuild-code', email, { path: '/sign-in', httpOnly: true, sameSite: 'lax', secure: url.protocol === 'https:', maxAge: 900 });
			// Too soon for another email: the code page counts down and then sends it.
			const wait = problem ? `&wait=${problem.wait}` : '';
			redirect(303, `/sign-in/code?next=${encodeURIComponent(safeNext(url.searchParams.get('next')))}${wait}`);
		}
		redirect(303, safeNext(url.searchParams.get('next')));
	}
};
