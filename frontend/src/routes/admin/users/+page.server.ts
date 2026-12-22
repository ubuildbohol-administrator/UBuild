import { list, query } from '#lib/server/api.ts';
import { requireAdmin } from '#lib/server/guard.ts';
import type { AdminUser } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireAdmin(event);
	const p = event.url.searchParams;
	const result = await list<AdminUser[]>(event, query('/admin/users', { q: p.get('q'), status: p.get('status'), page: p.get('page') }));
	return { users: result.data, paging: result.meta };
};
