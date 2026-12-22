import { list, query } from '#lib/server/api.ts';
import { requireAdmin } from '#lib/server/guard.ts';
import type { AuditEntry } from '#lib/types.ts';
import type { PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	await requireAdmin(event);
	const p = event.url.searchParams;
	const result = await list<AuditEntry[]>(event, query('/admin/audit', { kind: p.get('kind'), page: p.get('page') }));
	return { entries: result.data, paging: result.meta };
};
