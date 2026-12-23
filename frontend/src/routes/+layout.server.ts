import { myEmail } from '#lib/server/guard.ts';
import { season } from '#lib/server/season.ts';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async (event) => {
	const [me, email, look] = await Promise.all([event.locals.me(), myEmail(event), season(event)]);
	return { me, email, season: look };
};
