import { fail, type RequestEvent } from '@sveltejs/kit';

/** The same rule as registration, which the API enforces. */
export function checkNewPassword(form: FormData): { password: string } | { password?: undefined; fields: Record<string, string> } {
	const password = form.get('password');
	if (typeof password !== 'string' || password.length < 10 || password.length > 72 || !/\p{L}/u.test(password) || !/\d/.test(password))
		return { fields: { password: 'Use 10 to 72 characters, with letters and numbers.' } };
	if (password !== form.get('confirm')) return { fields: { confirm: 'The passwords are not the same.' } };
	return { password };
}

/** Sets the password and signs every other device out. */
export async function setPassword(event: RequestEvent, password: string) {
	const { error } = await event.locals.supabase.auth.updateUser({ password });
	if (error) {
		const message = error.code === 'same_password' ? 'Choose a password you have not used here before.' : 'The password could not be changed. Ask for a new link and try again.';
		return fail(400, { message, fields: { password: message } });
	}
	await event.locals.supabase.auth.signOut({ scope: 'others' });
	return null;
}
