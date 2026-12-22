import type { RequestEvent } from '@sveltejs/kit';

/** Emails a one-time code. Returns what to tell the person when that fails. */
export async function sendCode(event: RequestEvent, email: string) {
	const { error } = await event.locals.supabase.auth.signInWithOtp({ email, options: { shouldCreateUser: false } });
	if (!error) return null;
	console.error('Sign-in code was not sent', error.code);
	return error.status === 429 ? 'We cannot send another code yet. Wait a minute and try again.' : 'We could not send the code. Please try again in a few minutes.';
}

/** Opens a session with the code. This request then acts as that session. */
export async function useCode(event: RequestEvent, email: string, code: string) {
	const { data, error } = await event.locals.supabase.auth.verifyOtp({ email, token: code.replace(/\s/g, ''), type: 'email' });
	const token = data.session?.access_token;
	if (error || !token) return 'This code is not right or has expired.';
	event.locals.token = async () => token;
	return null;
}
