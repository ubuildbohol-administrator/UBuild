import { get, query } from '#lib/server/api.ts';
import type { Leaderboard, Meta } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const page = Math.max(1, Number(p.get('page')) || 1);
	const [filters, board] = await Promise.all([
		get<Meta>(event, '/meta', { anonymous: true }),
		get<Leaderboard>(
			event,
			query('/leaderboard', { period: p.get('period'), department: p.get('department'), category: p.get('category'), status: p.get('status'), page: page > 1 ? page : null }),
			{ anonymous: true }
		)
	]);
	return { filters, board, page };
};
