import { checkNewPassword, setPassword } from '#lib/server/password.ts';
import { fail, redirect } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async ({ locals, cookies }) => {
	// Only someone who just followed the emailed link. Everyone else changes their password in the settings.
	if (!(await locals.me()) || !cookies.get('ubuild-recovery')) redirect(303, '/forgot-password');
};

export const actions: Actions = {
	default: async (event) => {
		if (!(await event.locals.me()) || !event.cookies.get('ubuild-recovery')) redirect(303, '/forgot-password');
		const checked = checkNewPassword(await event.request.formData());
		if (checked.password === undefined) return fail(400, { message: 'Check the highlighted fields.', fields: checked.fields });
		const failure = await setPassword(event.locals.supabase, checked.password);
		if (failure) return failure;
		event.cookies.delete('ubuild-recovery', { path: '/' });
		redirect(303, '/dashboard');
	}
};
