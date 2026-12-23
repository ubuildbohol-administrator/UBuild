import { get } from '#lib/server/api.ts';
import type { QueueItem } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	event.depends('ubuild:queue');
	return { queue: await get<QueueItem[]>(event, '/admin/queue') };
};
