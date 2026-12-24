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
	new_year: '',
	valentines: '',
	graduation: '',
	fiesta: '',
	halloween: ''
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
