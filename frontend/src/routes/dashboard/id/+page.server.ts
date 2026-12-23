import { act, get } from '#lib/server/api.ts';
import { cardQr } from '#lib/server/qr.ts';
import type { MemberCard } from '#lib/types.ts';
import type { Actions, PageServerLoad } from './$types';

export const load: PageServerLoad = async (event) => {
	const card = await get<MemberCard>(event, '/me/card');
	return { card, qr: cardQr(event, card.code) };
};
export const actions: Actions = {
	request: (event) => act(event, 'POST', '/me/card/request'),
	cancel: (event) => act(event, 'DELETE', '/me/card/request')
};
