import { API_URL } from '$app/env/private';
import { identity } from '#lib/server/api.ts';
import type { RequestHandler } from './$types';

const refuse = (status: number, code: string, message: string) => Response.json({ error: { code, message } }, { status });

/** Passes browser calls on to the Rust API, adding the session from its httpOnly cookie. It decides nothing itself. */
const proxy: RequestHandler = async (event) => {
	const { request, url } = event;
	const write = request.method !== 'GET';
	// The cookie travels automatically, so changes must provably come from this site.
	if (write && request.headers.get('origin') !== url.origin) return refuse(403, 'bad_origin', 'This request did not come from UBuild.');
	const body = write ? await request.text() : undefined;
	if (body && body.length > 128 * 1024) return refuse(413, 'too_large', 'This is too long to send.');
	try {
		const response = await fetch(`${API_URL}/v1${url.pathname.slice('/api'.length)}${url.search}`, {
			method: request.method,
			headers: {
				...identity(event, await event.locals.token()),
				...(body && { 'content-type': 'application/json' }),
				'user-agent': request.headers.get('user-agent') ?? ''
			},
			body: body || undefined,
			signal: AbortSignal.timeout(15_000)
		});
		const headers = new Headers({ 'cache-control': 'private, no-store' });
		for (const name of ['content-type', 'retry-after', 'x-request-id']) {
			const value = response.headers.get(name);
			if (value) headers.set(name, value);
		}
		return new Response(response.status === 204 ? null : response.body, { status: response.status, headers });
	} catch {
		return refuse(503, 'unavailable', 'UBuild is not reachable right now. Please try again in a moment.');
	}
};

export const GET = proxy;
export const POST = proxy;
export const PUT = proxy;
export const DELETE = proxy;
