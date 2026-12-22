import { list, query } from '#lib/server/api.ts';
import type { ArchivedWeek } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const result = await list<ArchivedWeek[]>(event, query('/leaderboard/archive', { page: event.url.searchParams.get('page') }), { anonymous: true });
	return { weeks: result.data, paging: result.meta };
};
