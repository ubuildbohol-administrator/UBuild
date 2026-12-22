import { get } from '#lib/public.ts';
import type { WeekResults } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => ({ results: await get<WeekResults>(event, `/leaderboard/archive/${encodeURIComponent(event.params.week)}`) });
