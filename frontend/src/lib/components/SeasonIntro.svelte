<script lang="ts">
	/**
	 * A three-second welcome that names the current season when the site first opens, once per browser session per season.
	 * Everything moves with transform/opacity only (the compositor, not layout), the overlay never takes pointer events, and
	 * it is skipped for people who asked for less motion or data, or on weak devices — the same restraint as Falling.svelte.
	 */
	import type { Season } from '#lib/seasons.ts';

	let { season }: { season: Season } = $props();

	const TITLE: Record<Season, string> = {
		none: '',
		christmas: 'Merry Christmas',
		new_year: 'Happy New Year',
		valentines: "Happy Valentine's",
		graduation: 'Congratulations, Graduates!',
		fiesta: 'Fiesta Time!',
		halloween: 'Happy Halloween'
	};

	// Emblems ride the scene; each piece's style sets its colour, so one shape serves a whole season.
	const STAR = '<svg viewBox="0 0 24 24"><path d="M12 1 14.7 9.3 23 12 14.7 14.7 12 23 9.3 14.7 1 12 9.3 9.3Z" fill="currentColor"/></svg>';
	const HEART = '<svg viewBox="0 0 24 24"><path d="M12 21C12 21 2.6 14.3 2.6 8.1 2.6 5 5.2 3.4 7.8 4.5 9.7 5.3 12 7.7 12 7.7 12 7.7 14.3 5.3 16.2 4.5 18.8 3.4 21.4 5 21.4 8.1 21.4 14.3 12 21 12 21Z" fill="currentColor"/></svg>';
	const CAP = '<svg viewBox="0 0 24 24"><path d="M12 3.5 22.5 8.5 12 13.5 1.5 8.5Z" fill="currentColor"/><path d="M6 10.5V15c0 2.4 12 2.4 12 0v-4.5L12 13.3Z" fill="currentColor" opacity=".8"/><path d="M12 8.5H20.5V16" stroke="#f2b632" stroke-width="1" fill="none"/><circle cx="20.5" cy="16.6" r="1.5" fill="#f2b632"/></svg>';
	const BAT = '<svg viewBox="0 0 24 24"><g fill="currentColor"><ellipse cx="12" cy="12" rx="2" ry="2.8"/><path d="M10.3 11.5C7.6 9.2 5 9.5 3.3 10.5 5.2 10.8 4.6 12.7 5.9 13 4.6 13.3 5.2 14.6 6.8 14.3 8.1 14 9.6 13.2 10.3 11.9Z"/><path d="M13.7 11.5C16.4 9.2 19 9.5 20.7 10.5 18.8 10.8 19.4 12.7 18.1 13 19.4 13.3 18.8 14.6 17.2 14.3 15.9 14 14.4 13.2 13.7 11.9Z"/><path d="M11 9 10.6 7 12 8.5Z"/><path d="M13 9 13.4 7 12 8.5Z"/></g></svg>';
	const PENNANTS = ['#d8432b', '#f2b632', '#138a8a'];
	const PENNANT = (c: string) => `<svg viewBox="0 0 24 24"><path d="M4 4H20L12 15Z" fill="${c}"/></svg>`;

	const SANTA = `<svg viewBox="0 0 120 60">
		<path d="M58 30 Q76 25 91 29" stroke="#7a5230" stroke-width="1.6" fill="none"/>
		<g fill="#8a5a2b"><ellipse cx="96" cy="33" rx="12" ry="7"/><rect x="88" y="38" width="2.6" height="10" rx="1.3"/><rect x="101" y="38" width="2.6" height="10" rx="1.3"/><circle cx="110" cy="23" r="5"/></g>
		<path d="M107 17 103 10M110 17 114 10" stroke="#8a5a2b" stroke-width="1.6" fill="none" stroke-linecap="round"/>
		<circle cx="113" cy="22" r="1.6" fill="#e23b2e"/>
		<path d="M10 42h48a6 6 0 0 0 6-6v-7H54v7H14a6 6 0 0 0-4 6Z" fill="#b3202c"/>
		<path d="M8 45q-2 5 5 5h48q6 0 7-5" stroke="#8a1820" stroke-width="2.4" fill="none" stroke-linecap="round"/>
		<path d="M26 42V31a8 8 0 0 1 16 0v11Z" fill="#d42b3a"/>
		<circle cx="34" cy="23" r="6" fill="#f3c9a1"/>
		<path d="M28 23a6 6 0 0 0 12 0q-6 7-12 0Z" fill="#fff"/>
		<path d="M27 20q7-11 13 0Z" fill="#c21f2b"/><circle cx="40" cy="9.5" r="2.2" fill="#fff"/>
	</svg>`;

	const MOTIF: Record<Season, string> = { none: '', christmas: '', new_year: STAR, valentines: HEART, graduation: CAP, fiesta: '', halloween: BAT };
	const TINT: Record<Season, string> = { none: '', christmas: '', new_year: '#f2b632', valentines: '#e0315f', graduation: '#1b2a63', fiesta: '', halloween: '#5c3b82' };

	let show = $state(false);
	let pieces = $state<string[]>([]);
	let confetti = $state<string[]>([]);

	const rand = (lo: number, hi: number) => lo + Math.random() * (hi - lo);

	$effect(() => {
		if (season === 'none') return;
		const nav = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
		if (matchMedia('(prefers-reduced-motion: reduce)').matches || nav.connection?.saveData || (nav.deviceMemory ?? 8) < 2) return;
		const key = `intro:${season}`;
		if (sessionStorage.getItem(key)) return;
		sessionStorage.setItem(key, '1');

		const narrow = innerWidth < 768;
		const across = season === 'halloween';
		const rising = season === 'valentines';
		const n = across ? (narrow ? 4 : 7) : narrow ? 8 : 13;
		pieces = Array.from({ length: n }, () => {
			const dur = rand(2.2, 3);
			const base = `--size:${rand(1.6, across ? 3 : 2.7)}rem;--turn:${rand(-200, 200)}deg;--dur:${dur}s;--delay:${rand(0, across ? 0.6 : 1.4)}s`;
			if (across) return `top:${rand(8, 58)}%;${base};--turn:${rand(-12, 12)}deg`;
			return `left:${rand(2, 94)}%;top:${rising ? '110vh' : '-14vh'};${base}`;
		});
		confetti = ['new_year', 'graduation', 'fiesta'].includes(season)
			? Array.from({ length: narrow ? 14 : 22 }, () => `left:${rand(0, 98)}%;--size:${rand(0.5, 0.95)}rem;--turn:${rand(-360, 360)}deg;--dur:${rand(2.2, 3)}s;--delay:${rand(0, 1.3)}s`)
			: [];

		show = true;
		const t = setTimeout(() => (show = false), 3000);
		return () => clearTimeout(t);
	});

	const motion = $derived(season === 'valentines' ? 'rise' : 'fall');
</script>

{#if show}
	<div class="intro" data-scene={season} aria-hidden="true">
		<p class="title">{TITLE[season]}</p>

		{#if season === 'christmas'}
			<div class="santa">{@html SANTA}</div>
		{:else if season === 'halloween'}
			{#each pieces as p, i (i)}<span class="flyer" style="{p};color:{TINT.halloween}">{@html BAT}</span>{/each}
		{:else if season === 'fiesta'}
			{#each pieces as p, i (i)}<span class={motion} style={p}>{@html PENNANT(PENNANTS[i % 3]!)}</span>{/each}
		{:else if MOTIF[season]}
			{#each pieces as p, i (i)}<span class={motion} style="{p};color:{TINT[season]}">{@html MOTIF[season]}</span>{/each}
		{/if}

		{#each confetti as c, i (i)}<span class="confetti" style={c}></span>{/each}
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
	}
	.title {
		position: absolute;
		inset-inline: 0;
		top: 32%;
		text-align: center;
		padding-inline: 1rem;
		font-weight: 800;
		font-size: clamp(1.9rem, 7vw, 4.2rem);
		line-height: 1.05;
		color: var(--block, var(--primary));
		text-shadow: 0 2px 14px rgb(0 0 0 / 0.14);
		animation: pop 3s ease both;
	}
	.santa,
	.flyer,
	.fall,
	.rise,
	.confetti {
		position: absolute;
		display: block;
	}
	.santa {
		top: 26%;
		left: 0;
		width: min(44vw, 360px);
		animation: ride 3s cubic-bezier(0.45, 0, 0.5, 1) both;
	}
	.flyer {
		left: 0;
		width: var(--size);
		animation: ride var(--dur) linear var(--delay) both;
	}
	.fall,
	.rise {
		width: var(--size);
		height: var(--size);
		animation-duration: var(--dur);
		animation-delay: var(--delay);
		animation-fill-mode: both;
		animation-timing-function: cubic-bezier(0.3, 0, 0.5, 1);
	}
	.fall {
		animation-name: fall;
	}
	.rise {
		animation-name: rise;
	}
	.santa :global(svg),
	.flyer :global(svg),
	.fall :global(svg),
	.rise :global(svg) {
		width: 100%;
		height: 100%;
		display: block;
	}
	.confetti {
		top: -14vh;
		width: var(--size);
		height: calc(var(--size) * 1.8);
		border-radius: 1px;
		background: var(--bit-a);
		animation: fall var(--dur) linear var(--delay) both;
	}
	.confetti:nth-child(3n + 1) {
		background: var(--bit-b);
	}
	.confetti:nth-child(3n + 2) {
		background: var(--bit-c);
	}
	@keyframes pop {
		0% {
			opacity: 0;
			transform: scale(0.8);
		}
		14% {
			opacity: 1;
			transform: scale(1);
		}
		82% {
			opacity: 1;
			transform: scale(1);
		}
		100% {
			opacity: 0;
			transform: scale(1.04);
		}
	}
	@keyframes ride {
		from {
			transform: translateX(-18vw);
		}
		to {
			transform: translateX(118vw);
		}
	}
	@keyframes fall {
		to {
			transform: translateY(128vh) rotate(var(--turn));
		}
	}
	@keyframes rise {
		to {
			transform: translateY(-128vh) rotate(var(--turn));
			opacity: 0;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.intro {
			display: none;
		}
	}
</style>
