import { call, get, refuse } from '#lib/server/api.ts';
import type { AdminOverview } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => ({ overview: await get<AdminOverview>(event, '/admin/overview') });
export const actions: Actions = {
	archive: async (event) => {
		const result = await call<number>(event, 'POST', '/admin/leaderboard/archive');
		return result.ok ? { success: true as const, weeks: result.data } : refuse(result);
	}
};
