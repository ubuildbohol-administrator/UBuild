import { tick } from 'svelte';
import type { Season } from './seasons.ts';

/** The theme this administrator just chose, shown at once and ahead of what the server last said. Written only in the browser. */
export const look = $state<{ chosen?: Season }>({});

let wanted: Season = 'none';

/** Changes the whole page to a season, opening from the middle of `from` where the browser can. */
export function wear(season: Season, from: Element | null | undefined) {
	const root = document.documentElement;
	wanted = season;
	// The browser runs this a moment later. If the choice was taken back by then, it must not come back.
	const change = () => {
		look.chosen = wanted;
		root.dataset.season = wanted;
		return tick();
	};
	if (!from || !document.startViewTransition || matchMedia('(prefers-reduced-motion: reduce)').matches) return void change();
	const box = from.getBoundingClientRect();
	const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
	root.style.setProperty('--dress-x', `${x}px`);
	root.style.setProperty('--dress-y', `${y}px`);
	root.style.setProperty('--dress-r', `${Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y))}px`);
	root.classList.add('dressing');
	// Pressing another theme before this one has opened skips the rest of the animation, which is not an error.
	const moving = document.startViewTransition(change);
	moving.ready.catch(() => {});
	moving.finished.finally(() => root.classList.remove('dressing'));
}
