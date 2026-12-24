<script lang="ts">
	import anton from '@fontsource/anton/files/anton-latin-400-normal.woff2?url';
	import caveat from '@fontsource/caveat/files/caveat-latin-700-normal.woff2?url';
	import archivo from '@fontsource-variable/archivo/files/archivo-latin-wght-normal.woff2?url';
	import Printer from '@lucide/svelte/icons/printer';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { toast } from '#lib/toast.svelte.ts';

	// A small sticker-studio: shapes, icons and a renderer, all plain SVG so stickers stay sharp at any
	// print size and the 50+ pack is data, not 50 copy-pasted blobs.
	type Line = { t: string; s?: number; f?: string; w?: number; it?: boolean; fn?: string; sp?: number; y?: number };
	type Icon = { n: string; c: string; a?: string; y?: number; s?: number };
	type Sticker = { sh: string; bg: string; bg2?: string; fg?: string; ring?: string; gloss?: boolean; icon?: Icon; lines?: Line[]; name: string };

	const P = { blue: '#1f3fae', gold: '#f2b632', ink: '#13224e', navy: '#0d1b3e', cream: '#faf3e0', teal: '#0e8f8a', coral: '#e8503a', green: '#1fa463', purple: '#6a4bb8', orange: '#ef7a2e', sky: '#2ba6e0', pink: '#e85d9b', rose: '#e0566f', steel: '#51608a', amber: '#d98a1f', red: '#d8382b', lime: '#7fb53f', white: '#fff' };

	function polyPts(cx: number, cy: number, R: number, r: number, n: number, rot = -90): string {
		const p: string[] = [];
		for (let i = 0; i < 2 * n; i++) {
			const rad = i % 2 ? r : R;
			const a = (Math.PI / 180) * rot + (Math.PI * i) / n;
			p.push(`${(cx + rad * Math.cos(a)).toFixed(1)},${(cy + rad * Math.sin(a)).toFixed(1)}`);
		}
		return p.join(' ');
	}

	const DIE = 'stroke="#fff" stroke-width="12" paint-order="stroke" stroke-linejoin="round"';
	const BURST = polyPts(120, 120, 106, 88, 18);

	const SHAPE: Record<string, (b: string, d?: string) => string> = {
		circle: (b) => `<circle cx="120" cy="120" r="102" fill="${b}" ${DIE}/>`,
		rrect: (b) => `<rect x="24" y="24" width="192" height="192" rx="40" fill="${b}" ${DIE}/>`,
		hex: (b) => `<polygon points="120,18 206,69 206,171 120,222 34,171 34,69" fill="${b}" ${DIE}/>`,
		shield: (b) => `<path d="M120 24 L204 52 V116 C204 166 168 200 120 216 C72 200 36 166 36 116 V52 Z" fill="${b}" ${DIE}/>`,
		burst: (b) => `<polygon points="${BURST}" fill="${b}" ${DIE}/>`,
		octagon: (b) => `<polygon points="64,20 176,20 220,64 220,176 176,220 64,220 20,176 20,64" fill="${b}" ${DIE}/>`,
		pennant: (b) => `<path d="M48 42 H192 V150 L120 208 L48 150 Z" fill="${b}" ${DIE}/>`,
		bubble: (b) => `<path d="M40 58 H200 a20 20 0 0 1 20 20 V150 a20 20 0 0 1 -20 20 H112 L82 200 V190 H40 a20 20 0 0 1 -20 -20 V78 a20 20 0 0 1 20 -20 Z" fill="${b}" ${DIE}/>`,
		ticket: (b) => `<path d="M26 66 H214 V104 a14 14 0 0 0 0 28 V174 H26 V132 a14 14 0 0 0 0 -28 Z" fill="${b}" ${DIE}/>`,
		blob: (b) => `<path d="M120 20 C170 16 206 54 208 102 C210 150 188 208 120 210 C64 212 30 170 28 116 C26 64 70 24 120 20 Z" fill="${b}" ${DIE}/>`,
		// Drawn twice: one white edge around the whole ribbon, then the colours, so the tails stay joined to the banner.
		ribbon: (b, d = '#0d1b3e') => [DIE, ''].map((e) => `<path d="M42 140 H92 V196 L72 182 L52 196 Z M198 140 H148 V196 L168 182 L188 196 Z" fill="${d}" ${e}/><rect x="30" y="78" width="180" height="76" rx="12" fill="${b}" ${e}/>`).join('')
	};

	const IC: Record<string, (c: string, a?: string) => string> = {
		gear: (c) => `<polygon points="${polyPts(24, 24, 23, 16, 9, -90)}" fill="${c}"/><circle cx="24" cy="24" r="6" fill="#fff"/>`,
		bolt: (c) => `<path d="M27 3 L10 27 H21 L19 45 L38 19 H26 L30 3 Z" fill="${c}"/>`,
		cpu: (c) => `<rect x="15" y="15" width="18" height="18" rx="3" fill="${c}"/><rect x="21" y="21" width="6" height="6" rx="1.5" fill="#fff"/><g stroke="${c}" stroke-width="3" stroke-linecap="round"><path d="M19 15V9 M29 15V9 M19 33V39 M29 33V39 M15 19H9 M15 29H9 M33 19H39 M33 29H39"/></g>`,
		wrench: (c) => `<path d="M33 6 a9 9 0 0 0 -11 11 L7 32 l9 9 L31 26 a9 9 0 0 0 11 -11 l-7 7 -4 -4 Z" fill="${c}"/>`,
		flask: (c, a) => `<path d="M19 7 V20 L8 40 a4 4 0 0 0 4 6 H36 a4 4 0 0 0 4 -6 L29 20 V7" fill="none" stroke="${c}" stroke-width="3.4" stroke-linejoin="round"/><path d="M14 30 H34 L41 43 a3 3 0 0 1 -3 4 H10 a3 3 0 0 1 -3 -4 Z" fill="${a || c}"/><path d="M16 7 H32" stroke="${c}" stroke-width="3.4" stroke-linecap="round"/>`,
		heart: (c) => `<path d="M24 43 C6 30 4 17 13 12 C20 8 24 14 24 17 C24 14 28 8 35 12 C44 17 42 30 24 43 Z" fill="${c}"/><path d="M9 25 H17 L20 19 L25 32 L28 25 H39" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>`,
		plane: (c) => `<path d="M5 25 L43 7 L31 44 L24 30 Z" fill="${c}"/><path d="M24 30 L43 7" stroke="#fff" stroke-width="2.4"/>`,
		compass: (c) => `<path d="M24 9 L15 41 M24 9 L33 41" stroke="${c}" stroke-width="3.6" fill="none" stroke-linecap="round" stroke-linejoin="round"/><circle cx="24" cy="10" r="3.2" fill="${c}"/><path d="M16 37 a10 9 0 0 0 16 0" stroke="${c}" stroke-width="3.2" fill="none" stroke-linecap="round"/>`,
		bridge: (c) => `<path d="M4 20 Q24 4 44 20" fill="none" stroke="${c}" stroke-width="3"/><path d="M5 36 H43 M11 36 V20 M24 36 V9 M37 36 V20" stroke="${c}" stroke-width="3" stroke-linecap="round"/><path d="M11 20 L24 13 L37 20" fill="none" stroke="${c}" stroke-width="2.2"/>`,
		braces: (c) => `<path d="M19 7 C12 7 15 20 7 24 C15 28 12 41 19 41 M29 7 C36 7 33 20 41 24 C33 28 36 41 29 41" fill="none" stroke="${c}" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>`,
		bug: (c) => `<ellipse cx="24" cy="27" rx="11" ry="13" fill="${c}"/><circle cx="24" cy="15" r="6" fill="${c}"/><path d="M18 9 L13 4 M30 9 L35 4" stroke="${c}" stroke-width="2.6" stroke-linecap="round"/><g stroke="${c}" stroke-width="2.6" stroke-linecap="round"><path d="M13 22 L5 18 M13 30 L5 32 M35 22 L43 18 M35 30 L43 32"/></g><path d="M24 17 V39" stroke="#fff" stroke-width="2.4"/>`,
		coffee: (c) => `<path d="M9 16 H35 V28 a9 9 0 0 1 -9 9 H18 a9 9 0 0 1 -9 -9 Z" fill="${c}"/><path d="M35 19 a6 6 0 0 1 0 12" fill="none" stroke="${c}" stroke-width="3"/><path d="M16 11 q4 -4 0 -8 M24 11 q4 -4 0 -8" stroke="${c}" stroke-width="2.4" fill="none" stroke-linecap="round"/>`,
		rocket: (c, a) => `<path d="M24 4 c9 7 12 20 9 33 H15 c-3 -13 0 -26 9 -33 Z" fill="${c}"/><circle cx="24" cy="20" r="5" fill="#fff"/><path d="M15 31 l-7 8 8 -1 Z M33 31 l7 8 -8 -1 Z" fill="${a || c}"/><path d="M19 37 q5 9 10 0" fill="${a || c}"/>`,
		star: (c) => `<polygon points="${polyPts(24, 24, 22, 9, 5, -90)}" fill="${c}"/>`,
		bulb: (c, a) => `<circle cx="24" cy="19" r="13" fill="${c}"/><rect x="18" y="30" width="12" height="7" rx="2" fill="${a || c}"/><rect x="20" y="37" width="8" height="5" rx="2" fill="${a || c}"/><path d="M24 12 V26 M19 19 H29" stroke="#fff" stroke-width="2" stroke-linecap="round"/>`,
		hardhat: (c) => `<path d="M9 33 a15 15 0 0 1 30 0 Z" fill="${c}"/><rect x="21" y="13" width="6" height="11" rx="2" fill="${c}"/><rect x="4" y="32" width="40" height="6" rx="3" fill="${c}"/>`,
		robot: (c, a) => `<rect x="12" y="15" width="24" height="20" rx="5" fill="${c}"/><circle cx="19" cy="25" r="3" fill="#fff"/><circle cx="29" cy="25" r="3" fill="#fff"/><path d="M24 8 V15" stroke="${c}" stroke-width="3"/><circle cx="24" cy="7" r="3" fill="${a || c}"/>`,
		moon: (c) => `<path d="M34 25 a14 14 0 1 1 -13 -19 a11 11 0 0 0 13 19 Z" fill="${c}"/>`,
		ruler: (c) => `<g transform="rotate(-20 24 24)"><rect x="4" y="18" width="40" height="13" rx="2" fill="${c}"/><g stroke="#fff" stroke-width="2"><path d="M12 18 V24 M20 18 V26 M28 18 V24 M36 18 V26"/></g></g>`,
		battery: (c, a) => `<rect x="7" y="16" width="30" height="16" rx="3" fill="none" stroke="${c}" stroke-width="3"/><rect x="38" y="20" width="4" height="8" rx="1.5" fill="${c}"/><path d="M23 17 L17 26 H23 L21 31 L29 22 H23 Z" fill="${a || c}"/>`,
		wave: (c) => `<path d="M4 24 q6 -15 12 0 t12 0 t12 0" fill="none" stroke="${c}" stroke-width="3.4" stroke-linecap="round"/>`,
		terminal: (c, a) => `<rect x="6" y="10" width="36" height="28" rx="4" fill="${c}"/><path d="M13 20 L19 25 L13 30 M23 30 H33" stroke="${a || '#fff'}" stroke-width="3" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`,
		trophy: (c) => `<path d="M16 7 H32 V17 a8 8 0 0 1 -16 0 Z" fill="${c}"/><path d="M16 10 H9 a5 5 0 0 0 7 8 M32 10 H39 a5 5 0 0 1 -7 8" fill="none" stroke="${c}" stroke-width="2.6"/><rect x="21" y="25" width="6" height="7" fill="${c}"/><rect x="14" y="32" width="20" height="5" rx="2" fill="${c}"/>`,
		check: (c) => `<path d="M9 25 L20 37 L40 11" fill="none" stroke="${c}" stroke-width="5.5" stroke-linecap="round" stroke-linejoin="round"/>`,
		sun: (c) => `<circle cx="24" cy="24" r="10" fill="${c}"/><g stroke="${c}" stroke-width="3.2" stroke-linecap="round"><path d="M24 4 V10 M24 38 V44 M4 24 H10 M38 24 H44 M10 10 L14 14 M38 38 L34 34 M38 10 L34 14 M10 38 L14 34"/></g>`,
		blocku: (g, w = '#fff') => `<rect x="10" y="6" width="8" height="8" rx="1.5" fill="${g}"/><rect x="30" y="6" width="8" height="8" rx="1.5" fill="${g}"/><rect x="10" y="16" width="8" height="8" rx="1.5" fill="${w}"/><rect x="30" y="16" width="8" height="8" rx="1.5" fill="${w}"/><rect x="10" y="26" width="8" height="8" rx="1.5" fill="${w}"/><rect x="30" y="26" width="8" height="8" rx="1.5" fill="${w}"/><rect x="10" y="36" width="8" height="8" rx="1.5" fill="${w}"/><rect x="20" y="36" width="8" height="8" rx="1.5" fill="${w}"/><rect x="30" y="36" width="8" height="8" rx="1.5" fill="${w}"/>`,
		flame: (c, a) => `<path d="M24 4 c9 9 13 15 13 24 a13 13 0 0 1 -26 0 c0 -6 4 -11 7 -15 c1 7 4 7 4 2 c0 -5 -2 -8 2 -11 Z" fill="${c}"/><path d="M24 26 c3 3 4 6 4 9 a4 4 0 0 1 -8 0 c0 -3 2 -6 4 -9 Z" fill="${a || '#fff'}"/>`,
		infinity: (c) => `<path d="M24 24 c-4 -8 -16 -8 -16 0 c0 8 12 8 16 0 c4 -8 16 -8 16 0 c0 8 -12 8 -16 0 Z" fill="none" stroke="${c}" stroke-width="3.6" stroke-linejoin="round"/>`
	};

	function ico(o: Icon, y: number, s: number): string {
		return `<g transform="translate(120 ${y}) scale(${s}) translate(-24 -24)">${IC[o.n]!(o.c, o.a)}</g>`;
	}

	function txt(l: Line, y: number, fg: string): string {
		const fam = l.fn === 'anton' ? 'Anton, Archivo, sans-serif' : l.fn === 'script' ? 'Caveat, Archivo, cursive' : l.fn === 'mono' ? 'ui-monospace, Consolas, monospace' : 'Archivo, system-ui, sans-serif';
		const w = l.fn === 'anton' ? 400 : l.w ?? 800;
		const size = l.s ?? 30;
		const sp = l.sp ?? 0;
		return `<text x="120" y="${y}" text-anchor="middle" font-family="${fam}" font-weight="${w}" font-style="${l.it ? 'italic' : 'normal'}" font-size="${size}" letter-spacing="${sp}" fill="${l.f ?? fg}">${l.t}</text>`;
	}

	function render(s: Sticker): string {
		const fg = s.fg ?? P.ink;
		const out = [SHAPE[s.sh]!(s.bg, s.bg2)];
		if (s.ring) out.push(`<circle cx="120" cy="120" r="88" fill="none" stroke="${s.ring}" stroke-width="4"/>`);
		if (s.gloss) out.push('<ellipse cx="120" cy="86" rx="66" ry="32" fill="#fff" opacity="0.1"/>');
		const n = s.lines ? s.lines.length : 0;
		if (s.icon) out.push(ico(s.icon, s.icon.y ?? (n >= 2 ? 82 : n === 1 ? 92 : 120), s.icon.s ?? 1.3));
		if (s.lines) {
			const ys = s.icon ? (n === 1 ? [162] : n === 2 ? [152, 182] : [144, 170, 196]) : n === 1 ? [136] : n === 2 ? [108, 162] : [92, 130, 168];
			for (let i = 0; i < s.lines.length; i++) {
				const l = s.lines[i]!;
				out.push(txt(l, l.y ?? ys[i] ?? 120, fg));
			}
		}
		return `<svg viewBox="0 0 240 240">${out.join('')}</svg>`;
	}

	const A = (t: string, o: Partial<Line> = {}): Line => ({ t, fn: 'anton', sp: 0.5, ...o });

	const S: Sticker[] = [
		{ sh: 'circle', bg: P.blue, fg: P.white, ring: P.gold, gloss: true, icon: { n: 'blocku', c: P.gold, a: P.white, y: 92, s: 1.45 }, lines: [{ t: 'UBUILD', s: 30, sp: 3, f: P.white }], name: 'UBuild logo' },
		{ sh: 'rrect', bg: P.cream, fg: P.blue, lines: [A('WHERE UB', { s: 34, y: 104, f: P.blue }), A('BUILDS.', { s: 52, y: 158, f: P.blue })], name: 'Where UB builds' },
		{ sh: 'hex', bg: P.navy, fg: P.white, icon: { n: 'braces', c: P.gold, y: 94, s: 1.5 }, lines: [{ t: 'BUILT AT UB', s: 22, sp: 0.5, f: P.white }], name: 'Built at UB' },
		{ sh: 'burst', bg: P.coral, fg: P.white, icon: { n: 'star', c: P.gold, y: 102, s: 1.35 }, lines: [A('SPOTLIGHT', { s: 23, y: 150, f: P.white }), { t: 'pick of the week', s: 13, it: true, f: '#ffe3d8', y: 172 }], name: 'Spotlight' },
		{ sh: 'shield', bg: P.green, fg: P.white, icon: { n: 'check', c: P.white, y: 98, s: 1.4 }, lines: [A('VOTE', { s: 34, y: 158, f: P.white }), { t: 'for the build', s: 14, it: true, f: '#d6f3e4', y: 182 }], name: 'Vote' },
		{ sh: 'circle', bg: P.gold, fg: P.ink, gloss: true, icon: { n: 'star', c: P.coral, a: P.coral, y: 90, s: 1.3 }, lines: [A('FIESTA', { s: 36, y: 158, f: P.ink }), { t: 'season', s: 28, fn: 'script', f: P.blue, y: 190 }], name: 'Fiesta season' },
		{ sh: 'pennant', bg: P.blue, fg: P.white, icon: { n: 'rocket', c: P.gold, a: P.coral, y: 84, s: 1.3 }, lines: [A('PROJECT', { s: 22, y: 138, f: P.white }), A('DROP', { s: 30, y: 168, f: P.gold })], name: 'Project drop' },
		{ sh: 'shield', bg: P.navy, fg: P.white, icon: { n: 'trophy', c: P.gold, y: 96, s: 1.35 }, lines: [A('TOP 10', { s: 30, y: 156, f: P.gold }), { t: 'this week', s: 14, it: true, f: '#c7d2ee', y: 180 }], name: 'Top 10' },
		{ sh: 'circle', bg: P.teal, fg: P.white, icon: { n: 'sun', c: P.gold, y: 90, s: 1.35 }, lines: [{ t: 'UB · BOHOL', s: 24, sp: 1, f: P.white, y: 162 }], name: 'UB · Bohol' },
		{ sh: 'ribbon', bg: P.gold, bg2: P.amber, fg: P.ink, lines: [A('SHIP YOUR', { s: 22, y: 112, f: P.ink }), A('PROJECT', { s: 26, y: 140, f: P.ink })], name: 'Ship your project' },
		{ sh: 'blob', bg: P.purple, fg: P.white, icon: { n: 'bulb', c: P.gold, a: '#ffd98a', y: 92, s: 1.35 }, lines: [A('SHOWCASE', { s: 24, y: 154, f: P.white }), A('IT', { s: 24, y: 182, f: P.gold })], name: 'Showcase it' },
		{ sh: 'ticket', bg: P.cream, fg: P.blue, icon: { n: 'hardhat', c: P.blue, y: 104, s: 1.1 }, lines: [A('BUILDER', { s: 24, y: 150, f: P.blue }), { t: 'est. 2026', s: 14, it: true, f: P.amber, y: 170 }], name: 'Builder est. 2026' },
		{ sh: 'circle', bg: P.steel, fg: P.white, gloss: true, icon: { n: 'gear', c: P.gold, y: 90, s: 1.4 }, lines: [A('KEEP', { s: 28, y: 154, f: P.white }), A('BUILDING', { s: 24, y: 182, f: P.gold })], name: 'Keep building' },
		{ sh: 'rrect', bg: P.orange, fg: P.white, icon: { n: 'wrench', c: P.white, y: 80, s: 1.25 }, lines: [{ t: 'WORKS ON', s: 20, y: 150, f: P.white }, { t: 'MY MACHINE', s: 20, y: 176, f: P.navy }], name: 'Works on my machine' },
		{ sh: 'hex', bg: P.navy, fg: P.lime, icon: { n: 'terminal', c: P.lime, a: P.navy, y: 92, s: 1.35 }, lines: [{ t: 'HELLO, WORLD', s: 19, fn: 'mono', w: 700, f: P.lime, y: 160 }], name: 'Hello, World' },
		{ sh: 'bubble', bg: P.cream, fg: P.ink, lines: [{ t: 'commit &&', s: 22, fn: 'mono', w: 700, f: P.ink, y: 108 }, { t: 'push', s: 30, fn: 'mono', w: 700, f: P.green, y: 142 }], name: 'commit && push' },
		{ sh: 'circle', bg: P.coral, fg: P.white, icon: { n: 'bug', c: P.white, y: 90, s: 1.3 }, lines: [A('NO BUGS,', { s: 22, y: 154, f: P.white }), { t: 'only features', s: 14, it: true, f: '#ffe0d6', y: 178 }], name: 'No bugs' },
		{ sh: 'octagon', bg: P.red, fg: P.white, lines: [A('404', { s: 46, y: 108, f: P.white }), A('SLEEP', { s: 22, y: 146, f: P.white }), A('NOT FOUND', { s: 17, y: 174, f: '#ffd2cc' })], name: '404 sleep' },
		{ sh: 'rrect', bg: P.cream, fg: P.ink, icon: { n: 'coffee', c: '#6b4a2e', y: 84, s: 1.25 }, lines: [{ t: 'CAFFEINE', s: 20, y: 150, f: '#6b4a2e' }, { t: '→ CODE', s: 22, y: 176, f: P.blue }], name: 'Caffeine → Code' },
		{ sh: 'circle', bg: P.gold, fg: P.ink, ring: P.coral, gloss: true, icon: { n: 'bulb', c: P.coral, a: '#ff9a7a', y: 88, s: 1.3 }, lines: [A('BRIGHT', { s: 26, y: 156, f: P.ink }), A('IDEA', { s: 26, y: 184, f: P.coral })], name: 'Bright idea' },
		{ sh: 'hex', bg: P.teal, fg: P.white, icon: { n: 'robot', c: P.white, a: P.gold, y: 92, s: 1.35 }, lines: [{ t: 'BEEP BOOP', s: 24, sp: 1, f: P.white, y: 160 }], name: 'Beep boop' },
		{ sh: 'pennant', bg: P.steel, fg: P.white, icon: { n: 'gear', c: P.gold, y: 80, s: 1.1 }, lines: [{ t: 'PROTOTYPE', s: 17, y: 132, f: P.white }, A('→ PRODUCT', { s: 19, y: 160, f: P.gold })], name: 'Prototype → Product' },
		{ sh: 'shield', bg: P.cream, fg: P.blue, icon: { n: 'compass', c: P.blue, y: 94, s: 1.2 }, lines: [{ t: 'FORM FOLLOWS', s: 15, y: 152, f: P.blue }, { t: 'FUNCTION', s: 18, w: 900, f: P.coral, y: 176 }], name: 'Form follows function' },
		{ sh: 'circle', bg: P.green, fg: P.white, icon: { n: 'battery', c: P.white, a: P.gold, y: 90, s: 1.35 }, lines: [A('LOW POWER', { s: 17, y: 152, f: P.white }), A('HIGH OUTPUT', { s: 17, y: 178, f: P.gold })], name: 'Low power, high output' },
		{ sh: 'burst', bg: P.gold, fg: P.ink, icon: { n: 'check', c: P.green, y: 100, s: 1.3 }, lines: [A('STRESS', { s: 26, y: 152, f: P.ink }), A('TESTED', { s: 26, y: 180, f: P.green })], name: 'Stress tested' },
		{ sh: 'rrect', bg: P.navy, fg: P.lime, icon: { n: 'terminal', c: P.lime, a: P.navy, y: 86, s: 1.3 }, lines: [{ t: 'DEBUGGING…', s: 20, fn: 'mono', w: 700, f: P.lime, y: 160 }], name: 'Debugging' },
		{ sh: 'circle', bg: P.purple, fg: P.white, icon: { n: 'infinity', c: P.gold, y: 94, s: 1.35 }, lines: [A('BUILD.BREAK.', { s: 17, y: 156, f: P.white }), A('REPEAT.', { s: 22, y: 184, f: P.gold })], name: 'Build. Break. Repeat.' },
		{ sh: 'ribbon', bg: P.blue, bg2: P.navy, fg: P.white, icon: { n: 'ruler', c: P.gold, y: 62, s: 0.9 }, lines: [A('MEASURE TWICE', { s: 19, y: 128, f: P.white })], name: 'Measure twice' },
		{ sh: 'shield', bg: P.amber, fg: P.white, icon: { n: 'bridge', c: P.white, y: 90, s: 1.25 }, lines: [A('CIVIL ENG', { s: 21, y: 154, f: P.white }), { t: 'built to last', s: 13, it: true, f: '#fff2d9', y: 178 }], name: 'Civil Eng' },
		{ sh: 'pennant', bg: P.gold, fg: P.ink, icon: { n: 'bolt', c: P.ink, y: 80, s: 1.2 }, lines: [A('ELECTRICAL', { s: 18, y: 134, f: P.ink }), { t: 'stay grounded', s: 12, it: true, f: '#7a5a12', y: 156 }], name: 'Electrical' },
		{ sh: 'hex', bg: P.teal, fg: P.white, icon: { n: 'wave', c: P.gold, y: 88, s: 1.3 }, lines: [A('ELECTRONICS', { s: 17, y: 156, f: P.white }), { t: 'signal > noise', s: 12, it: true, f: '#c5efec', y: 178 }], name: 'Electronics' },
		{ sh: 'shield', bg: P.blue, fg: P.white, icon: { n: 'cpu', c: P.gold, y: 90, s: 1.25 }, lines: [{ t: 'COMPUTER ENG', s: 16, w: 900, f: P.white, y: 154 }, { t: 'hardware + soul', s: 12, it: true, f: '#c7d2ee', y: 178 }], name: 'Computer Eng' },
		{ sh: 'circle', bg: P.steel, fg: P.white, icon: { n: 'gear', c: P.gold, y: 88, s: 1.3 }, lines: [A('MECHANICAL', { s: 18, y: 156, f: P.white }), { t: 'torque talks', s: 12, it: true, f: '#dfe4f0', y: 178 }], name: 'Mechanical' },
		{ sh: 'pennant', bg: P.coral, fg: P.white, icon: { n: 'compass', c: P.white, y: 78, s: 1.15 }, lines: [A('ARCHITECTURE', { s: 15, y: 132, f: P.white }), { t: 'design the future', s: 11, it: true, f: '#ffe0d6', y: 154 }], name: 'Architecture' },
		{ sh: 'hex', bg: P.green, fg: P.white, icon: { n: 'braces', c: P.gold, y: 88, s: 1.3 }, lines: [{ t: 'IT', s: 30, w: 900, f: P.white, y: 150 }, { t: "git commit -m 'UB'", s: 11, fn: 'mono', w: 700, f: '#d6f3e4', y: 174 }], name: 'IT' },
		{ sh: 'shield', bg: P.navy, fg: P.lime, icon: { n: 'terminal', c: P.lime, a: P.navy, y: 90, s: 1.2 }, lines: [A('COMP SCI', { s: 21, y: 154, f: P.white }), { t: 'while(true) build', s: 11, fn: 'mono', w: 700, f: P.lime, y: 178 }], name: 'Comp Sci' },
		{ sh: 'circle', bg: P.orange, fg: P.white, icon: { n: 'gear', c: P.white, y: 88, s: 1.3 }, lines: [A('INDUSTRIAL', { s: 18, y: 154, f: P.white }), { t: 'optimize all', s: 12, it: true, f: '#ffe4cf', y: 178 }], name: 'Industrial' },
		{ sh: 'pennant', bg: P.purple, fg: P.white, icon: { n: 'flask', c: '#c9b4ff', a: P.gold, y: 78, s: 1.15 }, lines: [A('CHEMISTRY', { s: 18, y: 134, f: P.white }), { t: 'better by chem', s: 11, it: true, f: '#e5dcff', y: 156 }], name: 'Chemistry' },
		{ sh: 'shield', bg: P.rose, fg: P.white, icon: { n: 'heart', c: P.white, y: 90, s: 1.2 }, lines: [A('NURSING', { s: 22, y: 154, f: P.white }), { t: 'steady hands', s: 12, it: true, f: '#ffdbe3', y: 178 }], name: 'Nursing' },
		{ sh: 'pennant', bg: P.sky, fg: P.white, icon: { n: 'plane', c: P.white, y: 78, s: 1.2 }, lines: [A('AERO', { s: 24, y: 134, f: P.white }), { t: 'cleared for takeoff', s: 10, it: true, f: '#d6efff', y: 156 }], name: 'Aero' },
		{ sh: 'hex', bg: P.lime, fg: P.ink, icon: { n: 'ruler', c: P.ink, y: 88, s: 1.25 }, lines: [A('GEODETIC', { s: 19, y: 156, f: P.ink }), { t: 'know your coords', s: 11, it: true, f: '#3c5416', y: 178 }], name: 'Geodetic' },
		{ sh: 'circle', bg: P.ink, fg: P.white, gloss: true, icon: { n: 'coffee', c: P.gold, y: 90, s: 1.3 }, lines: [A('POWERED BY', { s: 16, y: 154, f: P.white }), A('COFFEE', { s: 24, y: 182, f: P.gold })], name: 'Powered by coffee' },
		{ sh: 'bubble', bg: P.gold, fg: P.ink, lines: [{ t: 'deadline?', s: 30, fn: 'script', f: P.ink, y: 108 }, { t: 'what deadline?', s: 24, fn: 'script', f: P.coral, y: 144 }], name: 'Deadline' },
		{ sh: 'burst', bg: P.blue, fg: P.white, lines: [A('TRUST ME', { s: 21, y: 104, f: P.white }), A("I'M AN", { s: 18, y: 132, f: '#c7d2ee' }), A('ENGINEER', { s: 21, y: 162, f: P.gold })], name: "Trust me, I'm an engineer" },
		{ sh: 'rrect', bg: P.coral, fg: P.white, lines: [A('FINAL YEAR', { s: 24, y: 110, f: P.white }), A('FINAL FORM', { s: 24, y: 150, f: P.gold })], name: 'Final form' },
		{ sh: 'circle', bg: P.teal, fg: P.white, lines: [A('GROUP', { s: 28, y: 104, f: P.white }), A('PROJECT', { s: 28, y: 136, f: P.white }), A('SURVIVOR', { s: 22, y: 168, f: P.gold })], name: 'Group project survivor' },
		{ sh: 'bubble', bg: P.cream, fg: P.ink, lines: [{ t: 'my code,', s: 24, fn: 'mono', w: 700, f: P.ink, y: 106 }, { t: 'my rules', s: 24, fn: 'mono', w: 700, f: P.blue, y: 140 }], name: 'My code, my rules' },
		{ sh: 'burst', bg: P.gold, fg: P.ink, lines: [A('A+', { s: 64, y: 120, f: P.ink }), A('ENERGY', { s: 20, y: 158, f: P.coral })], name: 'A+ energy' },
		{ sh: 'pennant', bg: P.blue, fg: P.white, icon: { n: 'flame', c: P.gold, a: P.coral, y: 80, s: 1.2 }, lines: [A('THESIS', { s: 22, y: 136, f: P.white }), A('MODE: ON', { s: 18, y: 164, f: P.gold })], name: 'Thesis mode' },
		{ sh: 'circle', bg: P.purple, fg: P.white, icon: { n: 'moon', c: P.gold, y: 88, s: 1.3 }, lines: [A('SLEEP IS', { s: 20, y: 152, f: P.white }), A('FOR THE WEAK', { s: 15, y: 178, f: '#e5dcff' })], name: 'Sleep is for the weak' },
		{ sh: 'rrect', bg: P.green, fg: P.white, lines: [A('EAT·SLEEP', { s: 22, y: 110, f: P.white }), A('BUILD·REPEAT', { s: 18, y: 150, f: P.gold })], name: 'Eat sleep build' },
		{ sh: 'bubble', bg: P.blue, fg: P.white, lines: [{ t: 'ctrl+z', s: 30, fn: 'mono', w: 700, f: P.gold, y: 108 }, { t: 'my life', s: 26, fn: 'mono', w: 700, f: P.white, y: 144 }], name: 'Ctrl+Z my life' },
		{ sh: 'shield', bg: P.gold, fg: P.ink, icon: { n: 'star', c: P.blue, y: 92, s: 1.25 }, lines: [A('FUTURE', { s: 24, y: 154, f: P.ink }), A('ENGINEER', { s: 20, y: 182, f: P.blue })], name: 'Future engineer' },
		{ sh: 'circle', bg: P.coral, fg: P.white, ring: P.gold, gloss: true, lines: [A('100%', { s: 44, y: 116, f: P.white }), A('UB', { s: 34, y: 160, f: P.gold })], name: '100% UB' }
	];

	const ROT = [-2.5, 1.5, -1, 2.5, -2, 1, 2, -1.5, 0.5, -3];
	const STICKERS = S.map((s, i) => ({ id: i, name: s.name, svg: render(s), rot: ROT[i % ROT.length] ?? 0 }));

	// Served by us, since the site's security policy blocks font hosts. The print page is a blob, so it needs full addresses.
	const face = (family: string, weight: string, url: string) => `@font-face{font-family:${family};font-weight:${weight};src:url("${new URL(url, page.url.href)}") format("woff2")}`;
	const FONTS = `<style>${face('Anton', '400', anton)}${face('Caveat', '700', caveat)}${face('Archivo', '100 900', archivo)}</style>`;

	/** Prints the pack on its own page, away from the admin chrome, so "Save as PDF" gives a clean A4 sheet. */
	function printSheet() {
		const grid = STICKERS.map((s) => `<figure>${s.svg}</figure>`).join('');
		const sheet = `<!doctype html><html lang="en"><head><meta charset="utf-8" /><title>UBuild stickers</title>${FONTS}<style>@page{size:A4;margin:10mm}*{box-sizing:border-box}body{margin:0;font-family:Archivo,system-ui,sans-serif}.grid{display:grid;grid-template-columns:repeat(4,1fr);gap:7mm}figure{margin:0;break-inside:avoid}figure svg{width:100%;height:auto;display:block}</style></head><body><div class="grid">${grid}</div></body></html>`;
		const url = URL.createObjectURL(new Blob([sheet], { type: 'text/html' }));
		const win = window.open(url, '_blank', 'width=900,height=1100');
		if (!win) {
			toast('Allow pop-ups for this page, then try again.', 'error');
			URL.revokeObjectURL(url);
			return;
		}
		win.onload = () => win.print();
		setTimeout(() => URL.revokeObjectURL(url), 60_000);
	}
</script>

<svelte:head>
	<title>Stickers | UBuild</title>
	{@html FONTS}
</svelte:head>
<div class="space-y-5">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1>Stickers</h1>
			<p class="text-muted-foreground mt-1 max-w-prose">A pack of {STICKERS.length} UBuild stickers — brand, engineering, the departments and some student-life humour — to share with your followers. Print on sticker paper, or on paper to cut out, and hand them around. In the print dialog choose <strong class="text-foreground font-semibold">Save as PDF</strong> to keep a copy, and set scale to <strong class="text-foreground font-semibold">100%</strong> for true size.</p>
		</div>
		<Button onclick={printSheet}><Printer class="size-4" aria-hidden="true" />Print / Save as PDF</Button>
	</div>
	<ul class="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5">
		{#each STICKERS as s (s.id)}
			<li class="panel flex flex-col items-center gap-3 p-4">
				<div class="sticker w-full max-w-[8.5rem]" style:transform="rotate({s.rot}deg)">{@html s.svg}</div>
				<p class="text-muted-foreground text-center text-xs">{s.name}</p>
			</li>
		{/each}
	</ul>
</div>

<style>
	.sticker :global(svg) {
		width: 100%;
		height: auto;
		display: block;
		filter: drop-shadow(0 0.35rem 0.7rem rgb(0 0 0 / 0.35));
	}
</style>
