import { list, query } from '#lib/public.ts';
import type { ArchivedWeek } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const result = await list<ArchivedWeek[]>(event, query('/leaderboard/archive', { page: event.url.searchParams.get('page') }));
	return { weeks: result.data, paging: result.meta };
};
