<script lang="ts">
	import { AFFILIATION, date, memberNo } from '#lib/format.ts';
	import type { MemberCard, Person } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import Logo from './Logo.svelte';
	import Verified from './Verified.svelte';

	/** A card the size of a bank card. It leans towards the mouse and turns over when pressed. */
	let { person, card, qr }: { person: Person; card: Pick<MemberCard, 'number' | 'student_id' | 'joined_at' | 'confirmed'>; qr: string } = $props();
	const number = $derived(memberNo(card));
	let back = $state(false);
	let lean = $state({ x: 0, y: 0 });

	function follow(event: PointerEvent & { currentTarget: HTMLElement }) {
		if (event.pointerType !== 'mouse') return;
		const box = event.currentTarget.getBoundingClientRect();
		lean = { x: (event.clientX - box.left) / box.width - 0.5, y: (event.clientY - box.top) / box.height - 0.5 };
	}
</script>

<div class="scene relative mx-auto w-full max-w-120">
	<div class="lean" style:--x={lean.x} style:--y={lean.y}>
		<div class={["turn", { back }]}>
			<section class="face" aria-label="Front of the ID" inert={back}>
				<div class="flex items-center justify-between"><span class="logo"><Logo /></span></div>
				<div class="flex items-center gap-[4cqw]">
					<div class="relative shrink-0">
						<Avatar {person} plain class="size-[20cqw] text-[6.6cqw]" />
						{#if person.verified}<Verified pioneer={person.pioneer} ceo={person.ceo} class="absolute -right-[1cqw] -bottom-[0.6cqw] size-[7.4cqw]" />{/if}
					</div>
					<div class="min-w-0">
						<p class="line-clamp-3 text-[4.9cqw] leading-[1.12] font-bold break-words">{person.name}</p>
						<p class="soft mt-[1cqw]">{AFFILIATION[person.affiliation] ?? person.affiliation}</p>
						<p class="soft line-clamp-2">{person.department.name}</p>
					</div>
				</div>
				<p class="num text-[4.6cqw] leading-none font-semibold tracking-wide">{number}</p>
				<span class="sheen" aria-hidden="true"></span>
			</section>
			<section class="face reverse" aria-label="Back of the ID" inert={!back}>
				<div class="flex h-full flex-col justify-between">
					<dl class="space-y-[2.2cqw]">
						<div><dt class="soft">ID number</dt><dd class="num text-[4cqw] font-semibold">{number}</dd></div>
						<div><dt class="soft">Member since</dt><dd class="text-[4cqw] font-semibold">{date(card.joined_at)}</dd></div>
						<div><dt class="soft">Affiliation</dt><dd class="text-[4cqw] font-semibold">{card.confirmed ? 'Confirmed' : 'Not confirmed yet'}</dd></div>
					</dl>
					<p class="soft text-balance">UBuild member card. Not a University of Bohol ID.</p>
				</div>
				<img src={qr} alt="QR code that opens the public profile" class="absolute top-1/2 right-[5cqw] size-[44cqw] -translate-y-1/2 rounded-[2.4cqw]" />
				<span class="sheen" aria-hidden="true"></span>
			</section>
		</div>
	</div>
	<button type="button" class="absolute inset-0 cursor-pointer rounded-[1.4rem]" onclick={() => (back = !back)} onpointermove={follow} onpointerleave={() => (lean = { x: 0, y: 0 })}><span class="sr-only">{back ? 'Show the front' : 'Show the back'}</span></button>
</div>

<style>
	.scene {
		container-type: inline-size;
		perspective: 75rem;
	}
	.lean,
	.turn {
		transform-style: preserve-3d;
	}
	.lean {
		transform: rotateX(calc(var(--y) * -14deg)) rotateY(calc(var(--x) * 16deg));
		transition: transform 0.2s ease-out;
	}
	.turn {
		position: relative;
		aspect-ratio: 85.6 / 53.98;
		transition: transform 0.7s cubic-bezier(0.3, 1.2, 0.4, 1);
	}
	.turn.back {
		transform: rotateY(180deg);
	}
	/* One object in both themes, like the printed card. */
	.face {
		--primary: #9db0ff;
		color-scheme: dark;
		position: absolute;
		inset: 0;
		display: flex;
		flex-direction: column;
		justify-content: space-between;
		overflow: hidden;
		border-radius: 3.7cqw;
		padding: 5cqw 32cqw 5cqw 5cqw;
		backface-visibility: hidden;
		background: #161e31 url('../assets/member-id-front.webp') center / cover;
		box-shadow: 0 0.5rem 1.25rem -0.5rem rgb(0 0 0 / 0.4);
		color: #f3f5fc;
	}
	.reverse {
		transform: rotateY(180deg);
		padding-right: 52cqw;
		background-image: url('../assets/member-id-back.webp');
	}
	.soft {
		color: #b9c3dd;
		font-size: 3.2cqw;
		line-height: 1.35;
	}
	.logo :global(svg) {
		height: 7cqw;
	}
	/* A band of light that moves with the mouse. */
	.sheen {
		position: absolute;
		inset: -50%;
		background: linear-gradient(115deg, transparent 42%, rgb(255 255 255 / 0.13) 50%, transparent 58%);
		transform: translateX(calc(var(--x) * 90%));
		transition: transform 0.2s ease-out;
		pointer-events: none;
	}
	@media (prefers-reduced-motion: reduce) {
		.lean {
			transform: none;
		}
		.turn,
		.sheen {
			transition: none;
		}
	}
</style>
