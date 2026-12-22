import { list, query } from '#lib/public.ts';
import type { PostCard } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const { data, meta } = await list<PostCard[]>(event, query('/posts', { page: event.url.searchParams.get('page') }));
	return { posts: data, paging: meta };
};
