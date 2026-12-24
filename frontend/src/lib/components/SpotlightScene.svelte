<script lang="ts">
	/**
	 * The cinematic night city behind the Spotlight billboard: a graded sky, a moon, searchlights sweeping the sky in a loop,
	 * twinkling stars, two parallax skylines with lit and neon windows, haze at the horizon, a road receding to the horizon
	 * with scrolling lane lines and car-light trails, drifting project cards, pedestrians, drifting bokeh and a vignette.
	 * All 2D SVG + CSS transforms (no WebGL). Counts and effects drop on weak devices; everything stills for reduced motion.
	 * Rendered on the client only, so the random layout never mismatches the server render.
	 */
	const rand = (a: number, b: number) => a + Math.random() * (b - a);
	const NEON = ['#ff5d8f', '#36d9d2', '#ffd98a', '#8ab4ff'];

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
					if (Math.random() < 0.2) continue;
					const lit = Math.random() < 0.4;
					const col = lit && Math.random() < 0.12 ? NEON[(Math.random() * NEON.length) | 0] : lit ? on : off;
					s += `<rect x="${wx | 0}" y="${wy | 0}" width="6" height="7" fill="${col}"/>`;
				}
			// A red aerial light on the taller rooftops.
			if (bh > hmax - 24 && Math.random() < 0.5) s += `<rect x="${(x + bw / 2) | 0}" y="${(top - 5) | 0}" width="3" height="5" fill="#ff5a44"/>`;
			x += bw + rand(8, 22);
		}
		return `<svg viewBox="0 0 1200 200" preserveAspectRatio="none">${s}</svg>`;
	}

	const PERSON = '<svg viewBox="0 0 20 44"><circle cx="10" cy="6" r="5" fill="#05070e"/><path d="M10 11c5 0 6 3 6 8v9H4v-9c0-5 1-8 6-8Z" fill="#05070e"/><rect class="l" x="6" y="26" width="3.3" height="17" rx="1.6" fill="#05070e"/><rect class="r" x="10.7" y="26" width="3.3" height="17" rx="1.6" fill="#05070e"/></svg>';
	const CARD = '<svg viewBox="0 0 92 62"><rect x="1" y="1" width="90" height="60" rx="7" fill="#172039" stroke="#2b3a5e"/><rect x="7" y="7" width="78" height="26" rx="4" fill="#24335a"/><circle cx="14" cy="45" r="5" fill="#3a4a74"/><rect x="23" y="41" width="40" height="4" rx="2" fill="#cdd6ee"/><rect x="23" y="49" width="28" height="3" rx="1.5" fill="#6b7aa0"/><rect x="70" y="43" width="14" height="9" rx="2" fill="#f2b632"/></svg>';

	let ready = $state(false);
	let weak = $state(false);
	let far = $state('');
	let near = $state('');
	let stars = $state<string[]>([]);
	let peds = $state<{ cls: string; style: string }[]>([]);
	let cards = $state<string[]>([]);
	let cars = $state<{ cls: string; style: string }[]>([]);
	let bokeh = $state<string[]>([]);

	$effect(() => {
		const nav = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
		weak = (nav.deviceMemory ?? 8) < 2 || navigator.hardwareConcurrency < 3 || !!nav.connection?.saveData;
		const narrow = innerWidth < 768;
		far = skyline(60, 120, '#1a2742', '#ffd98a', '#0e1525');
		near = skyline(90, 170, '#0b1526', '#ffcf7a', '#0a1020');
		stars = Array.from({ length: weak ? 14 : narrow ? 24 : 46 }, () => {
			const big = Math.random() < 0.18 ? 'big' : '';
			return `${big}|left:${rand(0, 100)}%;top:${rand(0, 52)}%;--tw:${rand(2, 5)}s;--d:-${rand(0, 5)}s`;
		});
		peds = Array.from({ length: weak ? 3 : narrow ? 4 : 7 }, () => {
			const dur = rand(13, 24);
			return { cls: Math.random() < 0.5 ? 'pr' : 'pl', style: `--dur:${dur}s;--d:-${rand(0, dur)}s;bottom:${rand(2, 12)}%;--h:${rand(26, 46)}px` };
		});
		cards = Array.from({ length: weak ? 3 : narrow ? 4 : 6 }, () => {
			const dur = rand(16, 30);
			return `--dur:${dur}s;--d:-${rand(0, dur)}s;top:${rand(30, 58)}%;--w:${rand(54, 92)}px;--sw:${rand(2.5, 4.5)}s`;
		});
		cars = Array.from({ length: weak ? 2 : narrow ? 4 : 6 }, (_, i) => {
			const dur = rand(3.5, 6);
			return { cls: i % 2 === 0 ? 'head' : 'tail', style: `--dur:${dur}s;--d:-${rand(0, dur)}s` };
		});
		bokeh = weak
			? []
			: Array.from({ length: narrow ? 3 : 5 }, () => {
					const sz = rand(40, 90);
					const col = Math.random() < 0.5 ? 'rgba(255,200,120,.16)' : 'rgba(130,170,255,.14)';
					return `width:${sz}px;height:${sz}px;left:${rand(5, 90)}%;top:${rand(8, 60)}%;background:radial-gradient(circle,${col},transparent 70%);--bx:${rand(-40, 40)}px;--by:${rand(-30, 20)}px;animation-duration:${rand(14, 26)}s;animation-delay:-${rand(0, 10)}s`;
				});
		ready = true;
	});
</script>

{#if ready}
	<div class="scene {weak ? 'lite' : ''}" aria-hidden="true">
		<div class="sky"></div>
		<div class="moon"></div>
		<div class="beams">
			<div class="beam cool b1"></div>
			<div class="beam warm b2"></div>
			<div class="beam cool b3"></div>
		</div>
		<div class="flare"></div>
		<div class="stars">{#each stars as s, i (i)}<i class={s.split('|')[0]} style={s.split('|')[1]}></i>{/each}</div>
		<div class="haze"></div>
		<div class="band far"><div class="tile">{@html far}</div><div class="tile">{@html far}</div></div>
		<div class="band near"><div class="tile">{@html near}</div><div class="tile">{@html near}</div></div>
		<div class="road">
			<div class="lane"></div>
			<div class="cars">{#each cars as c, i (i)}<span class="car {c.cls}" style={c.style}></span>{/each}</div>
		</div>
		{#if bokeh.length}<div class="bokeh">{#each bokeh as b, i (i)}<span style={b}></span>{/each}</div>{/if}
		<div class="cards">{#each cards as c, i (i)}<span class="card" style={c}><span class="cbob">{@html CARD}</span></span>{/each}</div>
		<div class="peds">{#each peds as p, i (i)}<span class="ped {p.cls}" style={p.style}><span class="face">{@html PERSON}</span></span>{/each}</div>
		<div class="grade"></div>
		<div class="vignette"></div>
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
	.sky {
		position: absolute;
		inset: 0;
		background:
			radial-gradient(130% 80% at 50% 80%, rgba(255, 176, 88, 0.2), transparent 52%),
			radial-gradient(90% 70% at 50% 72%, rgba(84, 120, 224, 0.22), transparent 60%),
			linear-gradient(#05060f 0%, #0a1024 42%, #0e1a3a 70%, #15264c 100%);
	}
	.moon {
		position: absolute;
		top: 8%;
		right: 13%;
		width: 78px;
		height: 78px;
		border-radius: 50%;
		background: radial-gradient(circle at 38% 36%, #fdf7e6, #efe6cb 55%, #d9cdab 100%);
		box-shadow:
			0 0 56px 14px rgba(253, 247, 230, 0.22),
			inset -8px -8px 18px rgba(150, 140, 110, 0.4);
	}
	/* Searchlights sweeping the sky from behind the billboard. */
	.beams {
		position: absolute;
		left: 0;
		right: 0;
		top: -6%;
		bottom: 30%;
	}
	.beam {
		position: absolute;
		bottom: 0;
		left: 50%;
		width: 54vw;
		height: 108%;
		margin-left: -27vw;
		transform-origin: 50% 100%;
		clip-path: polygon(49% 100%, 51% 100%, 74% 0, 26% 0);
		filter: blur(5px);
		mix-blend-mode: screen;
		will-change: transform;
	}
	.beam.warm {
		background: linear-gradient(to top, rgba(255, 228, 170, 0.62), rgba(255, 228, 170, 0.16) 52%, transparent 80%);
	}
	.beam.cool {
		background: linear-gradient(to top, rgba(158, 192, 255, 0.58), rgba(158, 192, 255, 0.14) 52%, transparent 80%);
	}
	.beam::after {
		content: '';
		position: absolute;
		inset: 0;
		clip-path: polygon(49.5% 100%, 50.5% 100%, 61% 0, 39% 0);
		background: linear-gradient(to top, rgba(255, 255, 255, 0.7), rgba(255, 255, 255, 0.18) 45%, transparent 70%);
	}
	.b1 {
		animation: sweep1 9s ease-in-out infinite alternate;
	}
	.b2 {
		opacity: 0.95;
		animation: sweep2 7s ease-in-out infinite alternate;
	}
	.b3 {
		animation: sweep3 11s ease-in-out infinite alternate;
	}
	.flare {
		position: absolute;
		bottom: 33%;
		left: 50%;
		width: 180px;
		height: 180px;
		margin-left: -90px;
		margin-bottom: -90px;
		border-radius: 50%;
		background: radial-gradient(circle, rgba(255, 235, 190, 0.5), transparent 68%);
		filter: blur(6px);
		mix-blend-mode: screen;
		animation: flarepulse 5s ease-in-out infinite;
	}
	.stars i {
		position: absolute;
		width: 2px;
		height: 2px;
		border-radius: 50%;
		background: #fff;
		animation: tw var(--tw) ease-in-out var(--d) infinite;
	}
	.stars i.big {
		width: 3px;
		height: 3px;
		box-shadow: 0 0 6px 1px rgba(255, 255, 255, 0.8);
	}
	.haze {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 34%;
		height: 16%;
		background: linear-gradient(to top, rgba(255, 186, 110, 0.16), rgba(120, 150, 230, 0.05) 60%, transparent);
		filter: blur(5px);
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
		opacity: 0.62;
		filter: blur(0.6px) saturate(0.85);
		animation: scroll 120s linear infinite;
	}
	.band.near {
		bottom: 35.5%;
		height: 31%;
		animation: scroll 70s linear infinite;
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
		background: linear-gradient(#0f1830 0%, #0a1020 40%, #05080f 100%);
		overflow: hidden;
	}
	.road::after {
		content: '';
		position: absolute;
		inset: 0;
		background:
			linear-gradient(90deg, transparent 40%, rgba(120, 150, 230, 0.12) 50%, transparent 60%),
			radial-gradient(60% 30% at 50% 0, rgba(255, 190, 110, 0.18), transparent 70%);
		mix-blend-mode: screen;
	}
	.lane {
		position: absolute;
		inset: 0;
		background: repeating-linear-gradient(0deg, #e7cf8f 0 7%, transparent 7% 22%);
		clip-path: polygon(48% 0, 52% 0, 63% 100%, 37% 100%);
		-webkit-mask: linear-gradient(transparent 1%, #000 42%);
		mask: linear-gradient(transparent 1%, #000 42%);
		animation: road 1.05s linear infinite;
	}
	.car {
		position: absolute;
		top: 2%;
		left: 50%;
		width: 6px;
		height: 6px;
		border-radius: 50%;
		will-change: transform, opacity;
	}
	.car.head {
		background: #fff6da;
		box-shadow: 0 0 10px 3px rgba(255, 240, 200, 0.9);
		animation: carR var(--dur) linear var(--d) infinite;
	}
	.car.tail {
		background: #ff5a44;
		box-shadow: 0 0 9px 3px rgba(255, 80, 60, 0.8);
		animation: carL var(--dur) linear var(--d) infinite;
	}
	.bokeh span {
		position: absolute;
		border-radius: 50%;
		filter: blur(10px);
		mix-blend-mode: screen;
		will-change: transform;
		animation-name: bokehDrift;
		animation-timing-function: ease-in-out;
		animation-iteration-count: infinite;
		animation-direction: alternate;
	}
	.grade {
		position: absolute;
		inset: 0;
		mix-blend-mode: overlay;
		opacity: 0.18;
		background: linear-gradient(120deg, #2b6cff 0%, transparent 45%, transparent 60%, #ff8a2b 100%);
	}
	.vignette {
		position: absolute;
		inset: 0;
		background: radial-gradient(135% 115% at 50% 40%, transparent 54%, rgba(0, 0, 0, 0.6));
	}
	.card {
		position: absolute;
		width: var(--w);
		animation: drift var(--dur) linear var(--d) infinite;
		filter: drop-shadow(0 6px 7px #0009);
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
	/* Lighter load on weak devices: no bokeh, un-blurred beams. */
	.lite .beam {
		filter: none;
	}
	@keyframes sweep1 {
		from {
			transform: rotate(-52deg);
		}
		to {
			transform: rotate(-10deg);
		}
	}
	@keyframes sweep2 {
		from {
			transform: rotate(-15deg);
		}
		to {
			transform: rotate(15deg);
		}
	}
	@keyframes sweep3 {
		from {
			transform: rotate(52deg);
		}
		to {
			transform: rotate(10deg);
		}
	}
	@keyframes flarepulse {
		0%,
		100% {
			opacity: 0.5;
			transform: scale(1);
		}
		50% {
			opacity: 0.85;
			transform: scale(1.12);
		}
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
	@keyframes carR {
		0% {
			transform: translate(-1px, 0) scale(0.3);
			opacity: 0;
		}
		12% {
			opacity: 1;
		}
		100% {
			transform: translate(42vw, 150px) scale(1.6);
			opacity: 0;
		}
	}
	@keyframes carL {
		0% {
			transform: translate(1px, 0) scale(0.3);
			opacity: 0;
		}
		12% {
			opacity: 1;
		}
		100% {
			transform: translate(-42vw, 150px) scale(1.6);
			opacity: 0;
		}
	}
	@keyframes bokehDrift {
		from {
			transform: translate(0, 0);
		}
		to {
			transform: translate(var(--bx), var(--by));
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
