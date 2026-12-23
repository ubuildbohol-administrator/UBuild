import { get } from '#lib/server/api.ts';
import { redirect } from '@sveltejs/kit';
import type { RequestHandler } from './$types';

/** Where the QR code on an ID leads. Printed cards keep working after a change of username. */
export const GET: RequestHandler = async (event) => redirect(302, `/u/${await get<string>(event, `/cards/${encodeURIComponent(event.params.code)}`, { anonymous: true })}`);
