import { safeNext } from '#lib/server/guard.ts';
import { redirect } from '@sveltejs/kit';
import type { RequestHandler } from './$types';

/** Where the links in our emails lead: exchanges the one-time token for a session. */
export const GET: RequestHandler = async ({ url, locals, cookies }) => {
	const token_hash = url.searchParams.get('token_hash');
	const type = url.searchParams.get('type');
	if (token_hash && (type === 'email' || type === 'recovery')) {
		const { error } = await locals.supabase.auth.verifyOtp({ token_hash, type });
		if (!error) {
			if (type === 'recovery') cookies.set('ubuild-recovery', '1', { path: '/', httpOnly: true, sameSite: 'lax', secure: url.protocol === 'https:', maxAge: 900 });
			redirect(303, safeNext(url.searchParams.get('next'), '/dashboard'));
		}
	}
	redirect(303, '/sign-in?expired');
};
