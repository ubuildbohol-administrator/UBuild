import { favicon } from '#lib/logo.ts';
import { season } from '#lib/server/season.ts';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) =>
	// Short cache so a season change reaches tabs soon; browsers cache favicons hard regardless.
	new Response(favicon(await season(event)), { headers: { 'content-type': 'image/svg+xml', 'cache-control': 'public, max-age=600' } });
