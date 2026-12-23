import { get } from '#lib/server/api.ts';
import { requireStaff } from '#lib/server/guard.ts';
import type { AdminOverview } from '#lib/types.ts';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async (event) => {
	event.depends('ubuild:queue');
	const me = await requireStaff(event);
	return { me, overview: await get<AdminOverview>(event, '/admin/overview') };
};
