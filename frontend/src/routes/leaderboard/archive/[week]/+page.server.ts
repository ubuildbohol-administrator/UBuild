import { get } from '#lib/server/api.ts';
import type { WeekResults } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ results: await get<WeekResults>(event, `/leaderboard/archive/${encodeURIComponent(event.params.week)}`, { anonymous: true }) });
