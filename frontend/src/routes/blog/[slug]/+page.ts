import { get } from '#lib/public.ts';
import type { Post } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ post: await get<Post>(event, `/posts/${encodeURIComponent(event.params.slug)}`) });
