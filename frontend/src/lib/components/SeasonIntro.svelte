<script lang="ts">
	/**
	 * A three-second welcome that introduces the current season when the site first opens, once per browser session per season.
	 * Depth comes from gradient-shaded figures, soft drop-shadows, a season-tinted spotlight and parallax bokeh; motion is all
	 * transform/opacity/light-filter, the overlay never takes pointer events, and the whole thing is skipped for people who asked
	 * for less motion or data, or on weak devices — the same restraint as Falling.svelte.
	 */
	import type { Season } from '#lib/seasons.ts';

	let { season }: { season: Season } = $props();

	const GLOW: Record<Season, string> = { none: '', christmas: '#ffdca8', new_year: '#f2c65a', valentines: '#ff86a8', graduation: '#f2b632', fiesta: '#f2b632', halloween: '#e8781e' };

	const SANTA = `<svg viewBox="-6 -10 150 80"><ellipse cx="60" cy="58" rx="54" ry="6" fill="#000" opacity=".16"/><path d="M118 32q10-3 12-11" stroke="url(#si-deer)" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M110 24l-4-8m4 8l5-8" stroke="#5c3b1e" stroke-width="2" fill="none" stroke-linecap="round"/><ellipse cx="108" cy="38" rx="13" ry="8" fill="url(#si-deer)"/><rect x="99" y="44" width="3" height="12" rx="1.5" fill="#5c3b1e"/><rect x="113" y="44" width="3" height="12" rx="1.5" fill="#5c3b1e"/><circle cx="122" cy="27" r="6" fill="url(#si-deer)"/><circle cx="126" cy="26" r="4.5" fill="#ff5a4a" opacity=".35"/><circle cx="126" cy="26" r="2.4" fill="url(#si-nose)"/><circle cx="120.5" cy="24.5" r="1" fill="#1a1a1a"/><path d="M64 32q18-5 32 2" stroke="#6b4a2a" stroke-width="2" fill="none"/><path d="M8 46h52a7 7 0 0 0 7-7v-8H60v8H14a7 7 0 0 0-6 7Z" fill="url(#si-sleigh)"/><path d="M60 31q6-6 14-5" stroke="url(#si-sleigh)" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M6 49q-3 6 6 6h52q7 0 8-6" stroke="#6e1119" stroke-width="3" fill="none" stroke-linecap="round"/><path d="M14 30c3-9 20-9 23 0Z" fill="#7a3b14"/><path d="M28 46V32a9 9 0 0 1 18 0v14Z" fill="url(#si-coat)"/><rect x="27" y="43" width="20" height="4" rx="2" fill="#fff"/><circle cx="37" cy="24" r="7" fill="#f6cda3"/><circle cx="34.5" cy="24" r="1" fill="#2a1a12"/><circle cx="40" cy="25" r="2.2" fill="#f2a088" opacity=".6"/><path d="M30 25a7 7 0 0 0 14 0q-7 8-14 0Z" fill="#fff"/><path d="M29 20q8-12 15 0Z" fill="#c21f2b"/><rect x="28" y="19" width="16" height="3" rx="1.5" fill="#fff"/><circle cx="44" cy="8" r="2.6" fill="#fff"/><path d="M44 34l8-3" stroke="#fff" stroke-width="2.4" fill="none" stroke-linecap="round"/></svg>`;
	const FLAKE = '<svg viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#fff" opacity=".85"/></svg>';
	const HEART = '<svg viewBox="0 0 24 24"><path d="M12 21.5C12 21.5 2.3 14.6 2.3 8 2.3 4.8 4.9 3.2 7.6 4.3 9.6 5.1 12 7.6 12 7.6 12 7.6 14.4 5.1 16.4 4.3 19.1 3.2 21.7 4.8 21.7 8 21.7 14.6 12 21.5 12 21.5Z" fill="url(#si-heart)"/><path d="M8 7.5c-1.2.1-2 .9-2.1 2" stroke="#fff" stroke-width="1.1" fill="none" opacity=".6" stroke-linecap="round"/></svg>';
	const CAP = '<svg viewBox="0 0 24 24"><path d="M12 3 23 8.3 12 13.6 1 8.3Z" fill="url(#si-cap)"/><path d="M12 3 23 8.3 12 10.5 1 8.3Z" fill="#fff" opacity=".12"/><path d="M5.5 10.3V15c0 2.6 13 2.6 13 0v-4.7L12 13.6Z" fill="url(#si-cap)"/><path d="M12 8.6H21V16" stroke="url(#si-gold)" stroke-width="1.1" fill="none"/><circle cx="21" cy="16.8" r="1.7" fill="url(#si-gold)"/></svg>';
	const STAR = '<svg viewBox="0 0 24 24"><path d="M12 0.5 14.9 9.1 23.5 12 14.9 14.9 12 23.5 9.1 14.9 0.5 12 9.1 9.1Z" fill="url(#si-gold)"/><circle cx="12" cy="12" r="2" fill="#fff" opacity=".85"/></svg>';
	const BAT = '<svg viewBox="0 0 24 24"><ellipse cx="12" cy="12.5" rx="2.1" ry="2.9" fill="url(#si-bat)"/><path d="M10.2 11.8C7.4 9.3 4.6 9.6 2.8 10.7 4.8 11 4.2 13 5.6 13.3 4.2 13.6 4.9 15 6.6 14.7 8 14.4 9.6 13.4 10.3 12Z" fill="url(#si-bat)"/><path d="M13.8 11.8C16.6 9.3 19.4 9.6 21.2 10.7 19.2 11 19.8 13 18.4 13.3 19.8 13.6 19.1 15 17.4 14.7 16 14.4 14.4 13.4 13.7 12Z" fill="url(#si-bat)"/><path d="M10.8 9.4 10.4 7.2 11.9 8.9ZM13.2 9.4 13.6 7.2 12.1 8.9Z" fill="url(#si-bat)"/><circle cx="11.2" cy="12" r=".5" fill="#ffd36b"/><circle cx="12.8" cy="12" r=".5" fill="#ffd36b"/></svg>';
	const MOON = '<svg viewBox="0 0 64 64"><circle cx="32" cy="32" r="28" fill="url(#si-moon)"/><circle cx="24" cy="26" r="4" fill="none" stroke="#c9b06f" stroke-width="1.5" opacity=".5"/><circle cx="40" cy="38" r="5.5" fill="#c9b06f" opacity=".3"/><circle cx="43" cy="22" r="3" fill="#c9b06f" opacity=".3"/></svg>';
	const PENNS = ['#e0492e', '#f2b632', '#17998f', '#2f6bd8'];
	const PENN = (c: string) => `<svg viewBox="0 0 24 26"><path d="M4 3H20L12 16Z" fill="${c}"/><path d="M4 3H20L12 7Z" fill="#fff" opacity=".18"/></svg>`;
	const FIRE = (c: string) => {
		let l = '';
		for (let a = 0; a < 12; a++) {
			const r = (a * 30 * Math.PI) / 180;
			l += `<line x1="45" y1="45" x2="${45 + Math.cos(r) * 40}" y2="${45 + Math.sin(r) * 40}" stroke="${c}" stroke-width="2.5" stroke-linecap="round"/><circle cx="${45 + Math.cos(r) * 42}" cy="${45 + Math.sin(r) * 42}" r="2.6" fill="${c}"/>`;
		}
		return `<svg viewBox="0 0 90 90" style="filter:drop-shadow(0 0 6px ${c})">${l}</svg>`;
	};

	const rand = (lo: number, hi: number) => lo + Math.random() * (hi - lo);

	let show = $state(false);
	let bokeh = $state<string[]>([]);
	let fore = $state<string[]>([]);
	let motif = $state<string[]>([]);
	let snow = $state<string[]>([]);
	let confetti = $state<string[]>([]);
	let bursts = $state<{ style: string; svg: string }[]>([]);

	$effect(() => {
		if (season === 'none') return;
		const nav = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
		if (matchMedia('(prefers-reduced-motion: reduce)').matches || nav.connection?.saveData || (nav.deviceMemory ?? 8) < 2 || navigator.hardwareConcurrency < 3) return;
		const key = `intro:${season}`;
		if (sessionStorage.getItem(key)) return;
		sessionStorage.setItem(key, '1');

		const narrow = innerWidth < 768;
		const glow = GLOW[season];
		bokeh = Array.from({ length: narrow ? 4 : 7 }, () => {
			const s = rand(30, 90);
			return `left:${rand(-5, 95)}%;top:${rand(-5, 90)}%;width:${s}px;height:${s}px;--glow:${glow};--d:${rand(4, 8)}s;--dx:${rand(-30, 30)}px;--dy:${rand(-20, 20)}px`;
		});
		// Out-of-focus foreground orbs: a shallow depth-of-field in front of the scene.
		fore = Array.from({ length: narrow ? 2 : 3 }, () => `left:${rand(-10, 88)}%;top:${rand(-10, 78)}%;width:${rand(90, 150)}px;height:${rand(90, 150)}px;--glow:${glow};--d:${rand(5, 9)}s;--dx:${rand(-40, 40)}px;--dy:${rand(-25, 25)}px`);
		const conf = (n: number, cols: string[]) => Array.from({ length: narrow ? Math.round(n * 0.65) : n }, (_, i) => `left:${rand(0, 98)}%;--size:${rand(0.4, 0.8)}rem;--ca:${cols[i % cols.length]};--dur:${rand(2.4, 3.4)}s;--delay:-${rand(0, 3)}s;--sp:${rand(0.6, 1.2)}s`);
		const list = (n: number, extra: (i: number) => string) => Array.from({ length: narrow ? Math.round(n * 0.7) : n }, (_, i) => extra(i));

		snow = [];
		motif = [];
		confetti = [];
		bursts = [];
		if (season === 'christmas') {
			snow = list(10, () => `left:${rand(0, 96)}%;--size:${rand(0.4, 0.8)}rem;--turn:${rand(-120, 120)}deg;--dur:${rand(4, 7)}s;--delay:-${rand(0, 6)}s`);
		} else if (season === 'halloween') {
			motif = list(6, () => `--size:${rand(2, 3.4)}rem;--dur:${rand(3, 4.4)}s;--delay:-${rand(0, 3)}s;top:${rand(6, 60)}%;--bob:${rand(0.9, 1.4)}s`);
		} else if (season === 'valentines') {
			motif = list(11, () => `left:${rand(2, 94)}%;--size:${rand(1.5, 2.8)}rem;--dur:${rand(3, 4.4)}s;--delay:-${rand(0, 4)}s;--sw:${rand(1.3, 2.2)}s`);
		} else if (season === 'new_year') {
			bursts = Array.from({ length: narrow ? 2 : 3 }, (_, i) => ({ style: `left:${rand(20, 80)}%;top:${rand(20, 55)}%;--dur:${rand(1.6, 2.4)}s;--delay:-${rand(0, 2)}s`, svg: FIRE(PENNS[i % 4]!) }));
			motif = list(7, () => `left:${rand(4, 92)}%;top:${rand(10, 80)}%;--size:${rand(1.1, 2)}rem;--tw:${rand(1.1, 1.9)}s`);
			confetti = conf(14, PENNS);
		} else if (season === 'graduation') {
			motif = list(9, () => `left:${rand(2, 94)}%;--size:${rand(1.8, 3)}rem;--turn:${rand(-160, 160)}deg;--dur:${rand(2.6, 3.6)}s;--delay:-${rand(0, 3)}s;--sp:${rand(1, 1.8)}s`);
			confetti = conf(16, ['#f2b632', '#2c3f8c', '#b9b39d']);
		} else if (season === 'fiesta') {
			motif = list(10, () => `left:${rand(2, 94)}%;--size:${rand(1.8, 2.8)}rem;--turn:${rand(-100, 100)}deg;--dur:${rand(2.6, 3.8)}s;--delay:-${rand(0, 3)}s;--sw:${rand(1.4, 2.2)}s`);
			confetti = conf(14, PENNS);
		}

		show = true;
		const t = setTimeout(() => (show = false), 3000);
		return () => clearTimeout(t);
	});
</script>

{#if show}
	<div class="intro" data-scene={season} aria-hidden="true" style="--glow:{GLOW[season]}">
		<div class="veil"></div>
		<svg class="defs" width="0" height="0" aria-hidden="true">
			<defs>
				<linearGradient id="si-coat" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ef4b4b" /><stop offset="1" stop-color="#951420" /></linearGradient>
				<linearGradient id="si-sleigh" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e23b45" /><stop offset="1" stop-color="#7f141c" /></linearGradient>
				<linearGradient id="si-deer" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#a97b45" /><stop offset="1" stop-color="#6b4522" /></linearGradient>
				<radialGradient id="si-nose"><stop offset="0" stop-color="#ff8a7a" /><stop offset="1" stop-color="#d31f10" /></radialGradient>
				<radialGradient id="si-moon" cx="38%" cy="35%"><stop offset="0" stop-color="#fff8e2" /><stop offset=".7" stop-color="#f1e1a8" /><stop offset="1" stop-color="#d4bd80" /></radialGradient>
				<radialGradient id="si-heart" cx="38%" cy="32%"><stop offset="0" stop-color="#ffb3c6" /><stop offset="1" stop-color="#d81e55" /></radialGradient>
				<linearGradient id="si-cap" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a4d87" /><stop offset="1" stop-color="#121f49" /></linearGradient>
				<linearGradient id="si-gold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffdf86" /><stop offset="1" stop-color="#dc9f1b" /></linearGradient>
				<radialGradient id="si-bat" cx="50%" cy="30%"><stop offset="0" stop-color="#8160ad" /><stop offset="1" stop-color="#3a2456" /></radialGradient>
			</defs>
		</svg>
		<div class="back">{#each bokeh as b, i (i)}<span class="bokeh" style={b}></span>{/each}</div>

		{#if season === 'christmas'}
			{#each snow as st, i (i)}<span class="piece fall" style={st}>{@html FLAKE}</span>{/each}
			<div class="hero"><div class="depth"><div class="bob">{@html SANTA}</div></div></div>
		{:else if season === 'halloween'}
			<div class="moon">{@html MOON}</div>
			{#each motif as st, i (i)}<span class="piece fly" style={st}><span class="bobwrap">{@html BAT}</span></span>{/each}
		{:else if season === 'valentines'}
			{#each motif as st, i (i)}<span class="piece rise" style={st}><span class="sway"><span class="pulse">{@html HEART}</span></span></span>{/each}
		{:else if season === 'new_year'}
			{#each bursts as b, i (i)}<span class="burst" style={b.style}>{@html b.svg}</span>{/each}
			{#each motif as st, i (i)}<span class="piece twinkle" style={st}>{@html STAR}</span>{/each}
		{:else if season === 'graduation'}
			{#each motif as st, i (i)}<span class="piece fall" style={st}><span class="spin">{@html CAP}</span></span>{/each}
		{:else if season === 'fiesta'}
			{#each motif as st, i (i)}<span class="piece fall" style={st}><span class="sway">{@html PENN(PENNS[i % 4]!)}</span></span>{/each}
		{/if}

		{#each confetti as c, i (i)}<span class="conf" style={c}></span>{/each}

		<div class="fore">{#each fore as f, i (i)}<span class="foreorb" style={f}></span>{/each}</div>
	</div>
{/if}

<style>
	.intro {
		position: fixed;
		inset: 0;
		z-index: 90;
		overflow: hidden;
		pointer-events: none;
		contain: strict;
		isolation: isolate;
	}
	.defs {
		position: absolute;
	}
	/* A season-tinted spotlight that fades in and out, so the depth and glow read over any page and the page stays visible. */
	.veil {
		position: absolute;
		inset: 0;
		background:
			radial-gradient(135% 115% at 50% 46%, transparent 60%, rgb(0 0 0 / 0.2) 100%),
			radial-gradient(44% 40% at 50% 40%, color-mix(in srgb, var(--glow) 24%, transparent), transparent 72%);
		opacity: 0;
		animation: veil 3s ease both;
	}
	.back {
		position: absolute;
		inset: 0;
		opacity: 0.5;
	}
	.bokeh {
		position: absolute;
		border-radius: 50%;
		background: radial-gradient(circle, var(--glow), transparent 70%);
		filter: blur(2px);
		animation: drift var(--d) ease-in-out infinite alternate;
	}
	.hero,
	.piece,
	.burst,
	.moon {
		position: absolute;
	}
	.hero {
		top: 50%;
		left: 0;
		translate: 0 -50%;
		width: min(46vw, 380px);
		perspective: 1000px;
		animation: ride 3.6s cubic-bezier(0.36, 0, 0.5, 1) both;
		filter: drop-shadow(0 10px 7px rgb(0 0 0 / 0.3));
	}
	/* The 3D fly-by: Santa banks and comes toward the camera as he crosses, then recedes. */
	.depth {
		transform-style: preserve-3d;
		animation: depth 3.6s ease-in-out both;
	}
	.bob {
		animation: bob 1.1s ease-in-out infinite;
	}
	.fore {
		position: absolute;
		inset: 0;
		z-index: 3;
	}
	.foreorb {
		position: absolute;
		border-radius: 50%;
		background: radial-gradient(circle, color-mix(in srgb, var(--glow) 65%, #fff), transparent 70%);
		filter: blur(14px);
		opacity: 0.32;
		animation: drift var(--d) ease-in-out infinite alternate;
	}
	.hero :global(svg),
	.piece :global(svg) {
		width: 100%;
		height: 100%;
		display: block;
		overflow: visible;
	}
	.piece {
		width: var(--size);
		height: var(--size);
	}
	.fall {
		top: -16vh;
		animation: fall var(--dur) var(--delay) linear both;
		filter: drop-shadow(0 3px 2px rgb(0 0 0 / 0.22));
	}
	.rise {
		bottom: -16vh;
		animation: rise var(--dur) var(--delay) ease-in both;
	}
	.fly {
		top: 0;
		left: 0;
		animation: ride var(--dur) var(--delay) linear both;
		filter: drop-shadow(0 4px 4px rgb(0 0 0 / 0.3));
	}
	.bobwrap {
		display: block;
		animation: bob var(--bob, 1.1s) ease-in-out infinite;
	}
	.spin {
		display: block;
		animation: spin var(--sp, 1.3s) linear infinite;
		transform-style: preserve-3d;
	}
	.sway {
		display: block;
		animation: sway var(--sw, 1.6s) ease-in-out infinite;
	}
	.pulse {
		display: block;
		animation: pulse 1s ease-in-out infinite;
		filter: drop-shadow(0 0 5px var(--glow));
	}
	.twinkle {
		animation: twinkle var(--tw, 1.4s) ease-in-out infinite;
		filter: drop-shadow(0 0 4px #ffe27a);
	}
	.conf {
		position: absolute;
		top: -16vh;
		width: var(--size);
		height: calc(var(--size) * 2);
		border-radius: 1px;
		background: linear-gradient(var(--ca), #ffffff88);
		animation: fall var(--dur) var(--delay) linear both, spin var(--sp) linear infinite;
		transform-style: preserve-3d;
	}
	.moon {
		top: 10%;
		right: 10%;
		width: 64px;
		height: 64px;
		filter: drop-shadow(0 0 18px #ffe9a8aa);
	}
	.burst {
		width: 90px;
		height: 90px;
		translate: -50% -50%;
		animation: burst var(--dur) var(--delay) ease-out infinite;
	}
	@keyframes veil {
		0% {
			opacity: 0;
		}
		22% {
			opacity: 1;
		}
		74% {
			opacity: 1;
		}
		100% {
			opacity: 0;
		}
	}
	@keyframes ride {
		from {
			transform: translateX(-24vw);
		}
		to {
			transform: translateX(122vw);
		}
	}
	@keyframes depth {
		0% {
			transform: translateZ(-160px) translateY(10px) rotateY(16deg);
		}
		50% {
			transform: translateZ(80px) translateY(-18px) rotateY(0deg);
		}
		100% {
			transform: translateZ(-180px) translateY(12px) rotateY(-16deg);
		}
	}
	@keyframes bob {
		0%,
		100% {
			transform: translateY(0) rotate(-1.5deg);
		}
		50% {
			transform: translateY(-7px) rotate(1.5deg);
		}
	}
	@keyframes fall {
		to {
			transform: translateY(132vh) rotate(var(--turn, 0deg));
		}
	}
	@keyframes rise {
		to {
			transform: translateY(-132vh);
			opacity: 0;
		}
	}
	@keyframes sway {
		0%,
		100% {
			transform: translateX(-10px);
		}
		50% {
			transform: translateX(10px);
		}
	}
	@keyframes pulse {
		0%,
		100% {
			transform: scale(1);
		}
		50% {
			transform: scale(1.18);
		}
	}
	@keyframes spin {
		to {
			transform: rotateY(360deg);
		}
	}
	@keyframes twinkle {
		0%,
		100% {
			opacity: 0.5;
			transform: scale(0.8) rotate(0);
		}
		50% {
			opacity: 1;
			transform: scale(1.2) rotate(25deg);
		}
	}
	@keyframes drift {
		to {
			transform: translate(var(--dx), var(--dy));
		}
	}
	@keyframes burst {
		0% {
			transform: scale(0.1);
			opacity: 0;
		}
		15% {
			opacity: 1;
		}
		100% {
			transform: scale(1.4);
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.intro {
			display: none;
		}
	}
</style>
