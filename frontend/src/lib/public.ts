import { browser } from '$app/env';
import { PUBLIC_API_URL } from '$app/env/public';
import { error, type LoadEvent } from '@sveltejs/kit';
import type { Me, PageMeta } from '#lib/types.ts';

type Event = Pick<LoadEvent, 'fetch'> & { parent: () => Promise<{ me?: Me | null }> };

/**
 * Data for a public page. The browser asks the API itself, which saves every click a trip through the page server.
 * `personal` answers depend on who is asking, so for signed-in people they go through this site, which holds the session.
 */
export async function list<T>(event: Event, path: string, personal = false): Promise<{ data: T; meta: PageMeta }> {
	const signedIn = (browser || personal) && !!(await event.parent()).me;
	const own = () => event.fetch(`/api${path}`);
	const response = await (personal && signedIn
		? own()
		: // Someone signed in may have just changed what they are looking at, so their browser checks for a newer copy.
			event
				.fetch(`${PUBLIC_API_URL}/v1${path}`, { cache: signedIn ? 'no-cache' : 'default' })
				// Some networks drop connections to the API's address; this site's own address still works then.
				.catch(own));
	const payload = await response.json().catch(() => null);
	if (!response.ok || !payload) error(response.ok ? 503 : response.status, payload?.error?.message ?? 'UBuild is not reachable right now. Please try again in a moment.');
	return payload;
}
export const get = async <T>(event: Event, path: string, personal?: boolean): Promise<T> => (await list<T>(event, path, personal)).data;

/** Builds `/path?a=b`, leaving out empty values. */
export function query(path: string, params: Record<string, string | number | null | undefined>) {
	const search = new URLSearchParams();
	for (const [key, value] of Object.entries(params)) if (value) search.set(key, String(value));
	return search.size ? `${path}?${search}` : path;
}
