import { call, refuse } from '#lib/server/api.ts';
import type { Actions } from './$types';

export const actions: Actions = {
	archive: async (event) => {
		const result = await call<number>(event, 'POST', '/admin/leaderboard/archive');
		return result.ok ? { success: true as const, weeks: result.data } : refuse(result);
	}
};
