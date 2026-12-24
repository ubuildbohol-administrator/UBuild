import { appIcon } from '#lib/logo.ts';
import { season } from '#lib/server/season.ts';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async (event) =>
	// Referenced from manifest.webmanifest; a PWA install bakes in whichever season is active at install time.
	new Response(appIcon(await season(event)), { headers: { 'content-type': 'image/svg+xml', 'cache-control': 'public, max-age=600' } });
