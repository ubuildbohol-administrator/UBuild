import { call, get, refuse, text } from '#lib/server/api.ts';
import type { Identity, Meta } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [identity, meta] = await Promise.all([get<Identity>(event, '/me/identity'), get<Meta>(event, '/meta', { anonymous: true })]);
	return { identity, departments: meta.departments };
};
const FIELDS = ['first_name', 'middle_name', 'surname', 'birthdate', 'phone', 'student_id', 'affiliation', 'department_id'];
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		const values = Object.fromEntries(FIELDS.map((name) => [name, text(form, name) ?? (name === 'middle_name' ? null : '')]));
		const result = await call<string>(event, 'PUT', '/me/identity', values);
		return result.ok ? { success: true as const, status: result.data } : refuse(result, values);
	}
};
