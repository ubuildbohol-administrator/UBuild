import { myEmail } from '#lib/server/guard.ts';
import type { LayoutServerLoad } from './$types';

export const load: LayoutServerLoad = async (event) => ({ me: await event.locals.me(), email: await myEmail(event) });
