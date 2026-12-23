import type { RequestEvent } from '@sveltejs/kit';
import { isSeason, type Season } from '#lib/seasons.ts';
import type { Site } from '#lib/types.ts';
import { call } from './api.ts';

/** shortcut: each web server remembers the theme by itself, so another one can be up to FRESH behind; share it once that matters. */
const FRESH = 15_000;
/** Older than this, a visitor waits for the answer, while the page's own data loads anyway. In between it is renewed behind their back. */
const USABLE = 60_000;
let known: Season = 'none';
let checked = 0;
let asking: Promise<void> | undefined;

export async function season(event: RequestEvent): Promise<Season> {
	const age = Date.now() - checked;
	if (age > FRESH) {
		asking ??= call<Site>(event, 'GET', '/site', undefined, { anonymous: true })
			.then((result) => void (result.ok && isSeason(result.data.theme) && remember(result.data.theme)))
			.finally(() => (asking = undefined));
		if (age > USABLE) await Promise.race([asking, new Promise((done) => setTimeout(done, 1000))]);
	}
	return known;
}
export function remember(value: Season) {
	known = value;
	checked = Date.now();
}
