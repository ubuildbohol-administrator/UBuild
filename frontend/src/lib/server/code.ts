import type { RequestEvent } from '@sveltejs/kit';

/** Supabase says how long to wait between two emails to one person. Without a number, the site's hourly limit is used up. */
export const waitFrom = (message: string) => Number(/after (\d+) second/.exec(message)?.[1] ?? 0);

/** Emails a one-time code. When that fails: what to tell the person, and whether it was only too soon. */
export async function sendCode(event: RequestEvent, email: string) {
	const { error } = await event.locals.supabase.auth.signInWithOtp({ email, options: { shouldCreateUser: false } });
	if (!error) return null;
	console.error('Sign-in code was not sent', error.code);
	if (error.status !== 429) return { message: 'We could not send the code. Please try again in a few minutes.' };
	const wait = waitFrom(error.message);
	return { message: wait ? `We just sent a code. You can ask for another in ${wait} seconds.` : 'UBuild has sent all the emails it can for now. Please try again later.', wait };
}

/** Opens a session with the code. This request then acts as that session. */
export async function useCode(event: RequestEvent, email: string, code: string) {
	const { data, error } = await event.locals.supabase.auth.verifyOtp({ email, token: code.replace(/\s/g, ''), type: 'email' });
	const token = data.session?.access_token;
	if (error || !token) return 'This code is not right or has expired.';
	event.locals.token = async () => token;
	return null;
}
