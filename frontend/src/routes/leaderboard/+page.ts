import { get, query } from '#lib/public.ts';
import type { Leaderboard, Meta } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const p = event.url.searchParams;
	const page = Math.max(1, Number(p.get('page')) || 1);
	const [filters, board] = await Promise.all([
		get<Meta>(event, '/meta'),
		get<Leaderboard>(event, query('/leaderboard', { period: p.get('period'), department: p.get('department'), category: p.get('category'), status: p.get('status'), page: page > 1 ? page : null }))
	]);
	return { filters, board, page };
};
