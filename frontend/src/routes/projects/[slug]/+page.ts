import { browser } from '$app/env';
import { get, list } from '#lib/public.ts';
import type { MyReview, ProjectDetail, Review, ViewerProjectState } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const project = await get<ProjectDetail>(event, `/projects/${encodeURIComponent(event.params.slug)}`);
	const { me } = await event.parent();
	const rest = Promise.all([
		list<Review[]>(event, `/projects/${project.id}/reviews`, true),
		me ? get<ViewerProjectState[]>(event, `/me/project-state?ids=${project.id}`, true) : null,
		me ? get<MyReview | null>(event, `/projects/${project.id}/review`, true) : null
	]).then(([reviews, viewer, mine]) => ({ reviews, viewer: viewer?.[0] ?? null, mine }));
	// The first page a visitor opens arrives complete. After that, a click shows the project at once and the reviews follow.
	if (!browser || document.documentElement.dataset.ready !== 'yes') return { project, rest: await rest };
	rest.catch(() => {}); // the page reports it
	return { project, rest };
};
