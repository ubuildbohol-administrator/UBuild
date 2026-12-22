import { API_URL } from '$app/env/private';
import { identity } from '#lib/server/api.ts';
import type { RequestHandler } from './$types';

/** Draft images. `<img>` cannot send a token, so this adds it. Published images load straight from the API. */
export const GET: RequestHandler = async (event) => {
	const { id, variant } = event.params;
	const response = await fetch(`${API_URL}/v1/media/images/${encodeURIComponent(id)}/${encodeURIComponent(variant)}`, {
		headers: identity(event, await event.locals.token())
	});
	if (!response.ok) return new Response(null, { status: response.status });
	return new Response(response.body, { headers: { 'content-type': 'image/webp', 'cache-control': 'private, max-age=300' } });
};
