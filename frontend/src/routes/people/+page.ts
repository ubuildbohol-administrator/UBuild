import { list, query } from '#lib/public.ts';
import type { FoundPerson } from '#lib/types.ts';
import type { PageLoad } from './$types';

export const load: PageLoad = async (event) => {
	const p = event.url.searchParams;
	const q = p.get('q')?.trim() ?? '';
	const { data, meta } = await list<FoundPerson[]>(event, query('/people', { q, page: p.get('page') }));
	return { q, people: data, paging: meta };
};
