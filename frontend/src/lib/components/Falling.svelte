<script lang="ts">
	/**
	 * Snow, confetti and the like, drifting behind the page. The browser's compositor moves the pieces with `transform` alone, so scrolling
	 * and typing never wait for them. The layout fetches this only once a page has loaded and is idle.
	 */
	const between = (low: number, high: number) => low + Math.random() * (high - low);
	const pieces = Array.from({ length: innerWidth < 768 ? 12 : 22 }, () => {
		const time = between(11, 24);
		return `left:${between(0, 98)}%;--size:${between(0.55, 1.35)}rem;--drift:${between(-5, 5)}rem;--turn:${between(-300, 300)}deg;opacity:${between(0.5, 1)};animation-duration:${time}s;animation-delay:${-between(0, time)}s`;
	});
</script>

<div class="sky" aria-hidden="true">{#each pieces as piece, i (i)}<span style={piece}></span>{/each}</div>

<style>
	/* Stops at the header and the tab bar: their blur would have to be drawn again for every piece that passes. */
	.sky {
		position: fixed;
		inset: calc(4.5rem + env(safe-area-inset-top)) 0 var(--tabs);
		z-index: -1;
		overflow: hidden;
		contain: strict;
		pointer-events: none;
		animation: appear 1.5s both;
	}
	span {
		position: absolute;
		top: -2rem;
		width: var(--size);
		height: var(--size);
		background: var(--bit-a);
		mask: var(--bit) center / contain no-repeat;
		animation: fall linear infinite;
	}
	span:nth-child(3n + 1) {
		background: var(--bit-b);
	}
	span:nth-child(3n + 2) {
		background: var(--bit-c);
	}
	/* Paper: narrow strips for confetti, small flags for the fiesta. */
	:global(:is([data-season='new_year'], [data-season='graduation'])) span {
		height: calc(var(--size) * 0.45);
		border-radius: 2px;
	}
	:global([data-season='fiesta']) span {
		clip-path: polygon(0 0, 100% 0, 50% 100%);
	}
	@keyframes fall {
		50% {
			transform: translate3d(var(--drift), 52vh, 0) rotate(calc(var(--turn) / 2));
		}
		to {
			transform: translate3d(0, 104vh, 0) rotate(var(--turn));
		}
	}
	@keyframes appear {
		from {
			opacity: 0;
		}
	}
</style>
