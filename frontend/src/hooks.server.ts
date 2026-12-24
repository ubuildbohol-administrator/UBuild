import { PUBLIC_API_URL, PUBLIC_SUPABASE_PUBLISHABLE_KEY, PUBLIC_SUPABASE_URL } from '$app/env/public';
import { API_URL, SUPABASE_URL } from '$app/env/private';
import { error } from '@sveltejs/kit';
import type { Handle, HandleFetch } from '@sveltejs/kit/hooks';
import { createServerClient } from '@supabase/ssr';
import { call, identity } from '#lib/server/api.ts';
import { maintenance, season } from '#lib/server/season.ts';
import { DOWN_PAGE } from '#lib/server/downPage.ts';
import { SEASONS } from '#lib/seasons.ts';
import type { Me } from '#lib/types.ts';

const AUTH_COOKIE = 'ubuild-auth';
const THEMES = ['light', 'dark'];

/** Runs `make` at most once per request. */
function once<T>(make: () => Promise<T>) {
	let value: Promise<T> | undefined;
	return () => (value ??= make());
}

const socket = PUBLIC_SUPABASE_URL.replace(/^http/, 'ws');
// Browsers enforce this together with the policy from vite.config.ts, so the stricter of the two wins.
const DEPLOYMENT_CSP = [
	`img-src 'self' data: blob: ${PUBLIC_API_URL} https://i.ytimg.com`,
	`connect-src 'self' ${PUBLIC_API_URL} ${PUBLIC_SUPABASE_URL} ${socket}${import.meta.env.DEV ? ' ws://localhost:5180' : ''}`
].join('; ');

export const handle: Handle = async ({ event, resolve }) => {
	const secure = event.url.protocol === 'https:';
	event.locals.supabase = createServerClient(SUPABASE_URL, PUBLIC_SUPABASE_PUBLISHABLE_KEY, {
		// httpOnly: scripts on the page never see the refresh token.
		cookieOptions: { name: AUTH_COOKIE, httpOnly: true, secure, sameSite: 'lax', path: '/' },
		// So the list of signed-in devices names the visitor's browser, not this server.
		global: { headers: { 'user-agent': event.request.headers.get('user-agent')?.slice(0, 300) ?? 'unknown' } },
		cookies: {
			getAll: () => event.cookies.getAll(),
			setAll: (cookies) => {
				for (const { name, value, options } of cookies) event.cookies.set(name, value, { ...options, httpOnly: true, secure, path: '/' });
			}
		}
	});
	const mayBeSignedIn = event.cookies.getAll().some((c) => c.name.startsWith(AUTH_COOKIE));
	event.locals.token = once(async () => {
		if (!mayBeSignedIn) return null;
		// The cookie is only a claim. The API verifies the token's signature on every request.
		const { data } = await event.locals.supabase.auth.getSession();
		return data.session?.access_token ?? null;
	});
	event.locals.me = once(async () => {
		if (!(await event.locals.token())) return null;
		const result = await call<Me>(event, 'GET', '/me');
		if (result.ok) return result.data;
		if (result.status >= 500) error(503, result.error.message);
		await event.locals.supabase.auth.signOut({ scope: 'local' });
		return null;
	});

	// With maintenance mode on, only staff get past this page, so they can still sign in and reach the admin to switch it off.
	const path = event.url.pathname;
	const alwaysOpen = path.startsWith('/api') || path.startsWith('/auth') || path.startsWith('/sign-in');
	const navigating = event.request.method === 'GET' && (event.request.headers.get('sec-fetch-dest') === 'document' || !!event.request.headers.get('accept')?.includes('text/html'));
	if (navigating && !alwaysOpen && (await maintenance(event))) {
		const me = await event.locals.me();
		if (!me || me.role === 'member')
			return new Response(DOWN_PAGE, { status: 503, headers: { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'retry-after': '3600' } });
	}

	const theme = event.cookies.get('theme') ?? '';
	const response = await resolve(event, {
		transformPageChunk: async ({ html }) => {
			if (!html.includes('%theme%')) return html;
			const look = await season(event);
			const [light, dark] = SEASONS[look].bar;
			return html.replace('%theme%', THEMES.includes(theme) ? theme : 'system').replaceAll('%season%', look).replace('%bar-light%', light).replace('%bar-dark%', dark);
		}
	});
	const { headers } = response;
	if (headers.get('content-type')?.startsWith('text/html')) {
		headers.append('content-security-policy', DEPLOYMENT_CSP);
		// Pages carry the visitor's name and state, so only their own browser may keep them.
		headers.set('cache-control', 'private, no-cache');
	}
	headers.set('x-content-type-options', 'nosniff');
	headers.set('x-frame-options', 'DENY');
	headers.set('referrer-policy', 'strict-origin-when-cross-origin');
	headers.set('permissions-policy', 'camera=(), microphone=(), geolocation=(), payment=()');
	if (secure) headers.set('strict-transport-security', 'max-age=63072000; includeSubDomains');
	return response;
};

/** While a page is built here, its public data comes over the server's own route to the API, counted against the visitor. */
export const handleFetch: HandleFetch = async ({ event, request, fetch }) => {
	if (!request.url.startsWith(`${PUBLIC_API_URL}/v1/`)) return fetch(request);
	const response = await fetch(API_URL + request.url.slice(PUBLIC_API_URL.length), { headers: identity(event, null), signal: AbortSignal.timeout(15_000) });
	const headers = new Headers({ 'access-control-allow-origin': event.url.origin });
	for (const name of ['content-type', 'cache-control']) if (response.headers.has(name)) headers.set(name, response.headers.get(name)!);
	return new Response(response.body, { status: response.status, headers });
};
