import { call, get, refuse, text } from '#lib/server/api.ts';
import { fail, redirect } from '@sveltejs/kit';
import type { Meta } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	if (await event.locals.me()) redirect(303, '/dashboard');
	return { departments: (await get<Meta>(event, '/meta', { anonymous: true })).departments };
};

const NEEDED = { first_name: 'first name', surname: 'surname', birthdate: 'birthdate', phone: 'phone number', student_id: 'student ID', affiliation: 'affiliation', department_id: 'department', email: 'email' };

export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		// The passwords are never sent back to the page.
		const values = Object.fromEntries([...Object.keys(NEEDED), 'middle_name'].map((name) => [name, text(form, name)]));
		const fields: Record<string, string> = {};
		for (const [name, label] of Object.entries(NEEDED)) if (!values[name]) fields[name] = `Enter your ${label}.`;
		const password = form.get('password');
		if (typeof password !== 'string' || !password) fields.password = 'Choose a password.';
		else if (password !== form.get('confirm')) fields.confirm = 'The passwords are not the same.';
		if (Object.keys(fields).length) return fail(400, { message: 'Check the highlighted fields.', fields, values });

		const result = await call<{ message: string }>(event, 'POST', '/register', { ...values, password, consent: form.get('consent') === 'on' });
		return result.ok ? { success: true as const, message: result.data.message } : refuse(result, values);
	}
};
