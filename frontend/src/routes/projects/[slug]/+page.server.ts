import { act, call } from '#lib/server/api.ts';
import { requireUser } from '#lib/server/guard.ts';
import type { ProjectDetail } from '#lib/types.ts';
import type { RequestEvent } from '@sveltejs/kit';
import type { Actions } from './$types';

// What the vote and bookmark buttons do before (or without) scripts.
const toggle = (what: 'vote' | 'bookmark') => async (event: RequestEvent) => {
	await requireUser(event);
	const active = (await event.request.formData()).get('active');
	const project = await call<ProjectDetail>(event, 'GET', `/projects/${encodeURIComponent(event.params.slug!)}`, undefined, { anonymous: true });
	return project.ok ? act(event, active ? 'PUT' : 'DELETE', `/projects/${project.data.id}/${what}`) : undefined;
};
export const actions: Actions = { vote: toggle('vote'), bookmark: toggle('bookmark') };
