import { API_URL } from '$app/env/private';
import { identity } from '#lib/server/api.ts';
import type { RequestHandler } from './$types';

/** Pictures of drafts. `<img>` cannot send a token, so this adds it. Published ones load straight from the API. */
export const GET: RequestHandler = async (event) => {
	const { path } = event.params;
	if (!/^((images|posts)\/[\w-]+\/\w+|logos\/[\w-]+)$/.test(path)) return new Response(null, { status: 404 });
	const response = await fetch(`${API_URL}/v1/media/${path}`, { headers: identity(event, await event.locals.token()) });
	if (!response.ok) return new Response(null, { status: response.status });
	return new Response(response.body, { headers: { 'content-type': 'image/webp', 'cache-control': 'private, max-age=300' } });
};
