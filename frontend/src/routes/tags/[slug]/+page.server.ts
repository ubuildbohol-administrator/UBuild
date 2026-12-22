import { get, list, query } from '#lib/server/api.ts';
import type { ProjectCard, Tag } from '#lib/types.ts';
import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const { slug } = event.params;
	const [tags, projects] = await Promise.all([
		get<Tag[]>(event, query('/tags', { q: slug }), { anonymous: true }),
		list<ProjectCard[]>(event, query('/projects', { tags: slug, page: event.url.searchParams.get('page') }), { anonymous: true })
	]);
	const tag = tags.find((t) => t.slug === slug);
	if (!tag && !projects.data.length) error(404, 'This tag does not exist.');
	return { name: tag?.name ?? slug, projects: projects.data, paging: projects.meta };
};
