import { get, list, query } from '#lib/public.ts';
import type { ProjectCard, Tag } from '#lib/types.ts';
import { error } from '@sveltejs/kit';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const { slug } = event.params;
	const [tags, projects] = await Promise.all([
		get<Tag[]>(event, query('/tags', { q: slug })),
		list<ProjectCard[]>(event, query('/projects', { tags: slug, page: event.url.searchParams.get('page') }))
	]);
	const tag = tags.find((t) => t.slug === slug);
	if (!tag && !projects.data.length) error(404, 'This tag does not exist.');
	return { name: tag?.name ?? slug, projects: projects.data, paging: projects.meta };
};
