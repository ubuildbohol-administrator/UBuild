import type { RequestEvent } from '@sveltejs/kit';
import { isSeason, type Season } from '#lib/seasons.ts';
import type { Site } from '#lib/types.ts';
import { call } from './api.ts';

/** shortcut: each web server remembers the theme by itself, so another one can be up to FRESH behind; share it once that matters. */
const FRESH = 15_000;
/** Older than this, a visitor waits for the answer, while the page's own data loads anyway. In between it is renewed behind their back. */
const USABLE = 60_000;
let known: Season = 'none';
let down = false;
let checked = 0;
let asking: Promise<void> | undefined;

/** Refreshes the site's theme and maintenance state from one shared read, waiting only when the last answer is too old. */
async function fresh(event: RequestEvent) {
	const age = Date.now() - checked;
	if (age > FRESH) {
		asking ??= call<Site>(event, 'GET', '/site', undefined, { anonymous: true })
			.then((result) => void (result.ok && remember(isSeason(result.data.theme) ? result.data.theme : 'none', result.data.maintenance)))
			.finally(() => (asking = undefined));
		if (age > USABLE) await Promise.race([asking, new Promise((done) => setTimeout(done, 1000))]);
	}
}
export async function season(event: RequestEvent): Promise<Season> {
	await fresh(event);
	return known;
}
export async function maintenance(event: RequestEvent): Promise<boolean> {
	await fresh(event);
	return down;
}
export function remember(value: Season, maintenanceOn = down) {
	known = value;
	down = maintenanceOn;
	checked = Date.now();
}
