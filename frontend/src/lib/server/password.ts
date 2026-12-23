import { PUBLIC_SUPABASE_PUBLISHABLE_KEY } from '$app/env/public';
import { SUPABASE_URL } from '$app/env/private';
import { fail } from '@sveltejs/kit';
import { createClient, type SupabaseClient } from '@supabase/supabase-js';

/** A session of its own when the password is right, apart from the visitor's cookie. Null when it is wrong. */
export async function withPassword(email: string, password: FormDataEntryValue | null) {
	const client = createClient(SUPABASE_URL, PUBLIC_SUPABASE_PUBLISHABLE_KEY, { auth: { persistSession: false, autoRefreshToken: false } });
	const { error } = await client.auth.signInWithPassword({ email, password: String(password ?? '') });
	return error ? null : client;
}

/** The same rule as registration, which the API enforces. */
export function checkNewPassword(form: FormData): { password: string } | { password?: undefined; fields: Record<string, string> } {
	const password = form.get('password');
	if (typeof password !== 'string' || password.length < 8 || password.length > 72 || !/\p{L}/u.test(password) || !/\d/.test(password))
		return { fields: { password: 'Use 8 to 72 characters, with letters and numbers.' } };
	if (password !== form.get('confirm')) return { fields: { confirm: 'The passwords are not the same.' } };
	return { password };
}

/** Sets the password and signs every other device out. */
export async function setPassword(supabase: SupabaseClient, password: string) {
	const { error } = await supabase.auth.updateUser({ password });
	if (error) {
		const message =
			error.code === 'same_password'
				? 'Choose a password you have not used here before.'
				: error.code === 'weak_password'
					? 'This password is too easy to guess. Choose another one.'
					: 'The password could not be changed. Ask for a new link and try again.';
		return fail(400, { message, fields: { password: message } });
	}
	await supabase.auth.signOut({ scope: 'others' });
	return null;
}
