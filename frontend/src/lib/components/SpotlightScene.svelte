<script lang="ts">
	/**
	 * The looping night city behind the Spotlight billboard: twinkling stars, two parallax skylines with lit windows, a road
	 * receding to the horizon with scrolling lane lines, project cards drifting past and pedestrians walking in a loop.
	 * All 2D SVG + CSS transforms — no WebGL. Counts drop on weak devices; everything stills for reduced motion. Rendered on the
	 * client only, so the random layout never mismatches the server render.
	 */
	const rand = (a: number, b: number) => a + Math.random() * (b - a);

	function skyline(hmin: number, hmax: number, fill: string, on: string, off: string): string {
		let s = '';
		let x = 0;
		while (x < 1200) {
			const bw = rand(46, 96);
			const bh = rand(hmin, hmax);
			const top = 200 - bh;
			s += `<rect x="${x | 0}" y="${top | 0}" width="${bw | 0}" height="${bh | 0}" fill="${fill}"/>`;
			for (let wy = top + 10; wy < 196; wy += 14)
				for (let wx = x + 8; wx < x + bw - 8; wx += 14) {
					if (Math.random() < 0.18) continue;
					s += `<rect x="${wx | 0}" y="${wy | 0}" width="6" height="7" fill="${Math.random() < 0.4 ? on : off}"/>`;
				}
			x += bw + rand(8, 22);
		}
		return `<svg viewBox="0 0 1200 200" preserveAspectRatio="none">${s}</svg>`;
	}

	const PERSON = '<svg viewBox="0 0 20 44"><circle cx="10" cy="6" r="5" fill="#05070e"/><path d="M10 11c5 0 6 3 6 8v9H4v-9c0-5 1-8 6-8Z" fill="#05070e"/><rect class="l" x="6" y="26" width="3.3" height="17" rx="1.6" fill="#05070e"/><rect class="r" x="10.7" y="26" width="3.3" height="17" rx="1.6" fill="#05070e"/></svg>';
	const CARD = '<svg viewBox="0 0 92 62"><rect x="1" y="1" width="90" height="60" rx="7" fill="#172039" stroke="#2b3a5e"/><rect x="7" y="7" width="78" height="26" rx="4" fill="#24335a"/><circle cx="14" cy="45" r="5" fill="#3a4a74"/><rect x="23" y="41" width="40" height="4" rx="2" fill="#cdd6ee"/><rect x="23" y="49" width="28" height="3" rx="1.5" fill="#6b7aa0"/><rect x="70" y="43" width="14" height="9" rx="2" fill="#f2b632"/></svg>';

	let ready = $state(false);
	let far = $state('');
	let near = $state('');
	let stars = $state<string[]>([]);
	let peds = $state<{ cls: string; style: string }[]>([]);
	let cards = $state<string[]>([]);

	$effect(() => {
		const nav = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
		const weak = (nav.deviceMemory ?? 8) < 2 || navigator.hardwareConcurrency < 3 || nav.connection?.saveData;
		const narrow = innerWidth < 768;
		far = skyline(60, 120, '#141c30', '#ffd98a', '#0e1525');
		near = skyline(90, 170, '#0c1324', '#ffcf7a', '#0a1020');
		stars = Array.from({ length: weak ? 14 : narrow ? 22 : 40 }, () => `left:${rand(0, 100)}%;top:${rand(0, 50)}%;--tw:${rand(2, 5)}s;--d:-${rand(0, 5)}s`);
		peds = Array.from({ length: weak ? 3 : narrow ? 4 : 7 }, () => {
			const dur = rand(13, 24);
			return { cls: Math.random() < 0.5 ? 'pr' : 'pl', style: `--dur:${dur}s;--d:-${rand(0, dur)}s;bottom:${rand(2, 12)}%;--h:${rand(26, 46)}px` };
		});
		cards = Array.from({ length: weak ? 3 : narrow ? 4 : 6 }, () => {
			const dur = rand(16, 30);
			return `--dur:${dur}s;--d:-${rand(0, dur)}s;top:${rand(28, 58)}%;--w:${rand(54, 92)}px;--sw:${rand(2.5, 4.5)}s`;
		});
		ready = true;
	});
</script>

{#if ready}
	<div class="scene" aria-hidden="true">
		<div class="stars">{#each stars as s, i (i)}<i style={s}></i>{/each}</div>
		<div class="band far"><div class="tile">{@html far}</div><div class="tile">{@html far}</div></div>
		<div class="band near"><div class="tile">{@html near}</div><div class="tile">{@html near}</div></div>
		<div class="road"></div>
		<div class="cards">{#each cards as c, i (i)}<span class="card" style={c}><span class="cbob">{@html CARD}</span></span>{/each}</div>
		<div class="peds">{#each peds as p, i (i)}<span class="ped {p.cls}" style={p.style}><span class="face">{@html PERSON}</span></span>{/each}</div>
	</div>
{/if}

<style>
	.scene {
		position: absolute;
		inset: 0;
		z-index: 0;
		pointer-events: none;
		overflow: hidden;
		contain: strict;
	}
	.stars i {
		position: absolute;
		width: 2px;
		height: 2px;
		border-radius: 50%;
		background: #fff;
		animation: tw var(--tw) ease-in-out var(--d) infinite;
	}
	.band {
		position: absolute;
		left: 0;
		display: flex;
		width: 200%;
	}
	.band.far {
		bottom: 40%;
		height: 26%;
		opacity: 0.7;
		filter: blur(0.4px);
		animation: scroll 90s linear infinite;
	}
	.band.near {
		bottom: 36%;
		height: 30%;
		animation: scroll 55s linear infinite;
	}
	.tile {
		flex: 0 0 50%;
		width: 50%;
		height: 100%;
	}
	.tile :global(svg) {
		width: 100%;
		height: 100%;
		display: block;
	}
	.road {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		height: 42%;
		clip-path: polygon(44% 0, 56% 0, 100% 100%, 0 100%);
		background: linear-gradient(#111a2e, #05080f);
		overflow: hidden;
	}
	.road::before {
		content: '';
		position: absolute;
		inset: 0;
		background: repeating-linear-gradient(0deg, #e7cf8f 0 7%, transparent 7% 22%);
		clip-path: polygon(48% 0, 52% 0, 63% 100%, 37% 100%);
		-webkit-mask: linear-gradient(transparent 1%, #000 42%);
		mask: linear-gradient(transparent 1%, #000 42%);
		animation: road 1.1s linear infinite;
	}
	.card {
		position: absolute;
		width: var(--w);
		animation: drift var(--dur) linear var(--d) infinite;
		filter: drop-shadow(0 6px 6px #0008);
	}
	.cbob {
		display: block;
		animation: cbob var(--sw) ease-in-out infinite;
	}
	.card :global(svg) {
		width: 100%;
		display: block;
	}
	.ped {
		position: absolute;
		height: var(--h);
		width: calc(var(--h) * 0.45);
	}
	.pr {
		animation: walkR var(--dur) linear var(--d) infinite;
	}
	.pl {
		animation: walkL var(--dur) linear var(--d) infinite;
	}
	.face {
		display: block;
		height: 100%;
		animation: bobp 0.5s ease-in-out infinite;
	}
	.pl .face {
		transform: scaleX(-1);
	}
	.ped :global(svg) {
		height: 100%;
		display: block;
		overflow: visible;
	}
	.ped :global(.l) {
		transform-box: fill-box;
		transform-origin: 50% 0;
		animation: swingA 0.5s ease-in-out infinite;
	}
	.ped :global(.r) {
		transform-box: fill-box;
		transform-origin: 50% 0;
		animation: swingB 0.5s ease-in-out infinite;
	}
	@keyframes scroll {
		to {
			transform: translateX(-50%);
		}
	}
	@keyframes road {
		to {
			background-position-y: 29%;
		}
	}
	@keyframes tw {
		0%,
		100% {
			opacity: 0.25;
		}
		50% {
			opacity: 1;
		}
	}
	@keyframes drift {
		from {
			transform: translateX(-18vw);
		}
		to {
			transform: translateX(118vw);
		}
	}
	@keyframes cbob {
		0%,
		100% {
			transform: translateY(-4px) rotate(-3deg);
		}
		50% {
			transform: translateY(4px) rotate(3deg);
		}
	}
	@keyframes walkR {
		from {
			transform: translateX(-14vw);
		}
		to {
			transform: translateX(116vw);
		}
	}
	@keyframes walkL {
		from {
			transform: translateX(116vw);
		}
		to {
			transform: translateX(-14vw);
		}
	}
	@keyframes bobp {
		0%,
		100% {
			transform: translateY(0);
		}
		50% {
			transform: translateY(-1.5px);
		}
	}
	@keyframes swingA {
		0%,
		100% {
			transform: rotate(17deg);
		}
		50% {
			transform: rotate(-17deg);
		}
	}
	@keyframes swingB {
		0%,
		100% {
			transform: rotate(-17deg);
		}
		50% {
			transform: rotate(17deg);
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.scene :global(*) {
			animation: none !important;
		}
	}
</style>
