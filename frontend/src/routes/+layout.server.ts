import { error } from '@sveltejs/kit';
import { myEmail } from '#lib/server/guard.ts';
import { maintenance, season } from '#lib/server/season.ts';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async (event) => {
	const [me, email, look, down] = await Promise.all([event.locals.me(), myEmail(event), season(event), maintenance(event)]);
	// Seals in-app navigations the maintenance page (served in hooks) does not pass through. Staff stay in to switch it off.
	if (down && (me?.role ?? 'member') === 'member') error(503, 'UBuild is under maintenance. Please check back soon.');
	return { me, email, season: look };
};
