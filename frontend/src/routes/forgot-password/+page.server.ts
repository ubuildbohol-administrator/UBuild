import { text } from '#lib/server/api.ts';
import { tooMany } from '#lib/server/throttle.ts';
import { fail } from '@sveltejs/kit';
import type { Actions } from './$types';

export const actions: Actions = {
	default: async ({ request, locals, getClientAddress }) => {
		const email = text(await request.formData(), 'email')?.toLowerCase();
		if (!email) return fail(400, { message: 'Enter your email.' });
		if (tooMany(`reset ${getClientAddress()}`, 5)) return fail(429, { message: 'Too many requests. Wait 10 minutes and try again.' });
		const { error } = await locals.supabase.auth.resetPasswordForEmail(email);
		if (error) console.error('password reset request failed', error.code ?? error.status);
		// The same answer either way, so nobody can find out who has an account.
		return { success: true as const };
	}
};
