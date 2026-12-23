import type { RequestEvent } from '@sveltejs/kit';
import { isSeason, type Season } from '#lib/seasons.ts';
import type { Site } from '#lib/types.ts';
import { call } from './api.ts';

/** shortcut: each web server remembers the theme by itself, so others follow a change up to this much later. */
const KEEP = 30_000;
let known: Season = 'none';
let checked = 0;
let asking: Promise<void> | undefined;

/** The site's theme. Only a server's very first visitor waits for it, at most a second; it is refreshed behind everyone else's back. */
export async function season(event: RequestEvent): Promise<Season> {
	if (Date.now() - checked > KEEP) {
		asking ??= call<Site>(event, 'GET', '/site', undefined, { anonymous: true })
			.then((result) => remember(result.ok && isSeason(result.data.theme) ? result.data.theme : known))
			.finally(() => (asking = undefined));
		if (!checked) await Promise.race([asking, new Promise((done) => setTimeout(done, 1000))]);
	}
	return known;
}
export function remember(value: Season) {
	known = value;
	checked = Date.now();
}
