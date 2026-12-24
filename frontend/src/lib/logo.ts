import type { Season } from '#lib/seasons.ts';

// The tile colour per season, matching each `--block` in seasons.css so the logo reads like the themed U on the page.
const TILE: Record<Season, string> = {
	none: '#1f3fae',
	christmas: '#b3202c',
	new_year: '#1b2a78',
	valentines: '#b8265a',
	graduation: '#1b2a63',
	fiesta: '#0b6b6b',
	halloween: '#41275c'
};

// A small seasonal emblem drawn over the U, in the 32-unit grid. Empty means the season is recolour-only for now.
const EMBLEM: Record<Season, string> = {
	none: '',
	// A Santa hat resting on the top-left of the U: red cone, white brim, white pom.
	christmas: '<path d="M3.6 7C4 1.8 9 0.5 12.6 2.2 13.6 3.2 13.2 5.2 12.9 7Z" fill="#d42b3a"/><rect x="2.6" y="5.9" width="11" height="3.1" rx="1.55" fill="#fff"/><circle cx="13" cy="2.1" r="2.1" fill="#fff"/>',
	// A gold sparkle with two small glints.
	new_year: '<path d="M8 0.4 L9.1 3.3 12.2 4.4 9.1 5.5 8 8.6 6.9 5.5 3.8 4.4 6.9 3.3Z" fill="#ffd34d"/><circle cx="12.4" cy="1.6" r="0.9" fill="#ffd34d"/><circle cx="3.4" cy="2.2" r="0.7" fill="#ffd34d"/>',
	// A soft pink heart.
	valentines: '<path d="M8 8.2 C8 8.2 2.6 5.3 2.6 2.8 2.6 1.2 4.1 0.5 5.4 1.1 6.4 1.6 8 3.4 8 3.4 8 3.4 9.6 1.6 10.6 1.1 11.9 0.5 13.4 1.2 13.4 2.8 13.4 5.3 8 8.2 8 8.2Z" fill="#ff8fab"/>',
	// A graduation cap (mortarboard) with a gold tassel.
	graduation: '<path d="M8 1 L14 3.9 8 6.8 2 3.9Z" fill="#eaf0ff"/><path d="M5 5 L5 6.6 C6.8 8 9.2 8 11 6.6 L11 5 8 6.4Z" fill="#c3cde6"/><path d="M8 4 L13.2 4 13.2 7.6" stroke="#f2b632" stroke-width="0.7" fill="none"/><circle cx="13.2" cy="8" r="1.1" fill="#f2b632"/>',
	// A string of festival bunting (red, gold, white pennants).
	fiesta: '<path d="M2 3 Q8 4.8 14 3" stroke="#fff" stroke-width="0.5" fill="none"/><path d="M3 3.1 L5.1 3.5 4 6.1Z" fill="#d8432b"/><path d="M7 4 L9 4 8 6.8Z" fill="#f2b632"/><path d="M11 3.5 L13 3.1 12 6.1Z" fill="#ffffff"/>',
	// An orange bat.
	halloween: '<g fill="#eb8f3a"><ellipse cx="8" cy="4.4" rx="1.2" ry="1.7"/><path d="M6.9 4.1 C5.2 2.7 3.6 2.9 2.5 3.5 3.7 3.7 3.3 4.9 4.1 5.1 3.3 5.3 3.7 6.1 4.7 5.9 5.5 5.7 6.5 5.2 6.9 4.3Z"/><path d="M9.1 4.1 C10.8 2.7 12.4 2.9 13.5 3.5 12.3 3.7 12.7 4.9 11.9 5.1 12.7 5.3 12.3 6.1 11.3 5.9 10.5 5.7 9.5 5.2 9.1 4.3Z"/><path d="M7.1 2.9 L6.9 1.9 7.8 2.7Z"/><path d="M8.9 2.9 L9.1 1.9 8.2 2.7Z"/></g>'
};

// The white U (one block fewer than the hero, so the gaps stay visible at 16 pixels) and the gold block, in a 32-unit grid.
const MARK = '<path d="M6 4h6v6H6zM6 12h6v6H6zM20 12h6v6h-6zM6 20h6a4 4 0 0 0 8 0h6a8 8 0 0 1-8 8h-4a8 8 0 0 1-8-8z" fill="#fff"/><path d="M20 4h6v6h-6z" fill="#f2b632"/>';

/** The browser-tab favicon for a season: a rounded tile in the season's colour, the white U, and any seasonal emblem. */
export function favicon(season: Season): string {
	return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="5" fill="${TILE[season]}"/>${MARK}${EMBLEM[season]}</svg>`;
}

/** The installed-app / PWA icon for a season: a full-bleed square (so a maskable crop looks right) with the U centred in the safe zone. */
export function appIcon(season: Season): string {
	return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" fill="${TILE[season]}"/><g transform="translate(11 11) scale(2.4375)">${MARK}${EMBLEM[season]}</g></svg>`;
}
