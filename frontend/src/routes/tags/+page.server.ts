import { get, query } from '#lib/server/api.ts';
import type { Tag } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const q = event.url.searchParams.get('q');
	return { q, tags: await get<Tag[]>(event, query('/tags', { q }), { anonymous: true }) };
};
