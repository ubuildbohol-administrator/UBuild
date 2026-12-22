import { act, call, get, list } from '#lib/server/api.ts';
import { requireUser } from '#lib/server/guard.ts';
import type { Comment, MyReview, ProjectDetail, Review, ViewerProjectState } from '#lib/types.ts';
import type { RequestEvent } from '@sveltejs/kit';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [project, me] = await Promise.all([
		get<ProjectDetail>(event, `/projects/${encodeURIComponent(event.params.slug)}`, { anonymous: true }),
		event.locals.me()
	]);
	const [comments, reviews, viewer, mine] = await Promise.all([
		list<Comment[]>(event, `/projects/${project.id}/comments`),
		list<Review[]>(event, `/projects/${project.id}/reviews`),
		me ? get<ViewerProjectState[]>(event, `/me/project-state?ids=${project.id}`) : null,
		me ? get<MyReview | null>(event, `/projects/${project.id}/review`) : null
	]);
	return { project, comments, reviews, viewer: viewer?.[0] ?? null, mine };
};

// What the vote and bookmark buttons do before (or without) scripts.
const toggle = (what: 'vote' | 'bookmark') => async (event: RequestEvent) => {
	await requireUser(event);
	const active = (await event.request.formData()).get('active');
	const project = await call<ProjectDetail>(event, 'GET', `/projects/${encodeURIComponent(event.params.slug!)}`, undefined, { anonymous: true });
	return project.ok ? act(event, active ? 'PUT' : 'DELETE', `/projects/${project.data.id}/${what}`) : undefined;
};
export const actions: Actions = { vote: toggle('vote'), bookmark: toggle('bookmark') };
