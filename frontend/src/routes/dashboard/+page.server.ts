import { get } from '#lib/server/api.ts';
import type { MyProject, Notification } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const [projects, notifications] = await Promise.all([get<MyProject[]>(event, '/me/projects'), get<Notification[]>(event, '/me/notifications')]);
	return { projects, notifications: notifications.slice(0, 5) };
};
