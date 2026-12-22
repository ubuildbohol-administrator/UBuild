import type { RequestHandler } from './$types';

/** The short-lived access token, for uploads and live notifications. The refresh token never leaves its httpOnly cookie. */
export const GET: RequestHandler = async ({ locals, request }) => {
	const from = request.headers.get('sec-fetch-site');
	if (from && from !== 'same-origin') return new Response(null, { status: 403 });
	return Response.json({ token: await locals.token() }, { headers: { 'cache-control': 'no-store' } });
};
