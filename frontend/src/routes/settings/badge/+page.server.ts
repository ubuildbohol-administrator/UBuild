import { act } from '#lib/server/api.ts';
import { requireUser } from '#lib/server/guard.ts';
import { error } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	if (!(await requireUser(event)).badge) error(404, 'There is no invitation for this account.');
};
export const actions: Actions = { default: (event) => act(event, 'PUT', '/me/badge') };
