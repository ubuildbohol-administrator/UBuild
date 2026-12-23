import { act, list, query } from '#lib/server/api.ts';
import { cardQr } from '#lib/server/qr.ts';
import type { CardRequest } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const p = event.url.searchParams;
	const result = await list<CardRequest[]>(event, query('/admin/cards', { status: p.get('status'), page: p.get('page') }));
	return { requests: result.data.map((r) => ({ ...r, qr: cardQr(event, r.card.code) })), paging: result.meta };
};
export const actions: Actions = {
	default: async (event) => {
		const form = await event.request.formData();
		return act(event, 'PUT', `/admin/cards/${encodeURIComponent(String(form.get('id')))}`, { state: form.get('state') });
	}
};
