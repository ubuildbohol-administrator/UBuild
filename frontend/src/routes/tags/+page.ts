import { get, query } from '#lib/public.ts';
import type { Tag } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const q = event.url.searchParams.get('q');
	return { q, tags: await get<Tag[]>(event, query('/tags', { q })) };
};
