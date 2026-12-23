<script lang="ts">
	import { AFFILIATION } from '#lib/format.ts';
	import type { Person } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import Verified from './Verified.svelte';

	/** A name that leads to the profile, with the check mark and, for a mouse, a small card on hover. */
	let { person, class: className = '' }: { person: Person; class?: string } = $props();
	let link: HTMLElement;
	let place = $state<string>();
	let timer: ReturnType<typeof setTimeout>;

	function soon(event: PointerEvent, open: boolean) {
		clearTimeout(timer);
		if (event.pointerType === 'mouse') timer = setTimeout(open ? show : hide, open ? 300 : 150);
	}
	function show() {
		const box = link.getBoundingClientRect();
		const left = Math.max(8, Math.min(box.left, innerWidth - 360));
		place = `left:${left}px;${box.bottom + 210 > innerHeight ? `bottom:${innerHeight - box.top + 8}px` : `top:${box.bottom + 8}px`}`;
	}
	const hide = () => (place = undefined);
	$effect(() => () => clearTimeout(timer));
</script>

<svelte:window onscroll={place ? hide : undefined} onkeydown={place ? (event) => event.key === 'Escape' && hide() : undefined} />
<span bind:this={link} class="inline-flex max-w-full min-w-0 items-center gap-1 {className}" role="presentation" onpointerenter={(e) => soon(e, true)} onpointerleave={(e) => soon(e, false)}>
	<a href="/u/{person.handle}" class="truncate hover:underline">{person.name}</a>{#if person.verified}<Verified pioneer={person.pioneer} ceo={person.ceo} />{/if}
	{#if place}
		<!-- In the browser's top layer, so no list or panel can cut it off. The link says the same to screen readers. -->
		<span popover="manual" {@attach (el: HTMLElement) => el.showPopover()} style={place} class="card bg-popover text-popover-foreground shadow-lift fixed inset-auto m-0 w-76 rounded-xl border p-4 text-left text-sm font-normal whitespace-normal" aria-hidden="true">
			<span class="flex items-center gap-3">
				<Avatar {person} class="size-14 text-lg" />
				<span class="min-w-0">
					<span class="flex items-center gap-1 text-base font-bold"><span class="truncate">{person.name}</span>{#if person.verified}<Verified pioneer={person.pioneer} ceo={person.ceo} class="size-5" />{/if}</span>
					<span class="text-muted-foreground block truncate">@{person.handle}</span>
				</span>
			</span>
			<span class="mt-3 block font-semibold">{person.department.name}</span>
			<span class="text-muted-foreground block">{AFFILIATION[person.affiliation] ?? person.affiliation}</span>
		</span>
	{/if}
</span>

<style>
	.card {
		animation: appear 0.16s ease-out;
	}
	@keyframes appear {
		from {
			opacity: 0;
			transform: translateY(4px) scale(0.98);
		}
	}
</style>
