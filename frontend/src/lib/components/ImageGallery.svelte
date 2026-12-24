<script lang="ts">
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import X from '@lucide/svelte/icons/x';
	import type { Image } from '#lib/types.ts';
	import ProjectImage from './ProjectImage.svelte';

	let { images, title, draft = false }: { images: Image[]; title: string; draft?: boolean } = $props();
	let dialog: HTMLDialogElement;
	let strip: HTMLUListElement;
	let index = $state(0);
	let isOpen = $state(false);
	let slide = $state(0);
	let touchX = 0;

	const current = $derived(images[index]);
	const alt = (image: Image, i: number) => image.alt_text || image.caption || `${title}, screenshot ${i + 1}`;

	function open(i: number) {
		index = i;
		isOpen = true;
		dialog.showModal();
	}
	const move = (step: number) => (index = (index + step + images.length) % images.length);
	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'ArrowRight') move(1);
		else if (event.key === 'ArrowLeft') move(-1);
		else if (event.key === 'Home') index = 0;
		else if (event.key === 'End') index = images.length - 1;
	}
</script>

<!-- A swipeable strip on phones, a grid from tablets up. `relative` keeps the sr-only labels inside it, or they widen the whole page. -->
<ul
	bind:this={strip}
	onscroll={() => (slide = Math.round(strip.scrollLeft / strip.clientWidth))}
	class="relative -mx-4 flex snap-x snap-mandatory gap-3 overflow-x-auto px-4 pb-2 sm:mx-0 sm:grid sm:grid-cols-2 sm:overflow-visible sm:p-0 {images.length > 2 ? 'lg:grid-cols-3' : ''}"
>
	{#each images as image, i (image.id)}
		<li class="w-full shrink-0 snap-center sm:w-auto">
			<button type="button" onclick={() => open(i)} class="hover:border-primary block w-full overflow-hidden rounded-lg border transition-colors">
				<ProjectImage {image} alt={alt(image, i)} {draft} sizes="(min-width: 1024px) 270px, (min-width: 640px) 45vw, 92vw" class="aspect-[4/3] w-full object-cover" />
				<span class="sr-only">Open larger</span>
			</button>
			{#if image.caption}<p class="text-muted-foreground mt-1.5 text-sm">{image.caption}</p>{/if}
		</li>
	{/each}
</ul>
{#if images.length > 1}
	<div class="mt-1 flex justify-center gap-1.5 sm:hidden" aria-hidden="true">
		{#each images as image, i (image.id)}<span class="size-1.5 rounded-full {i === slide ? 'bg-primary' : 'bg-input/50'}"></span>{/each}
	</div>
{/if}

<!-- The browser's own modal dialog traps focus, closes on Escape and returns focus afterwards. -->
<dialog
	bind:this={dialog}
	{onkeydown}
	onclose={() => (isOpen = false)}
	onclick={(event) => event.target === dialog && dialog.close()}
	ontouchstart={(event) => (touchX = event.touches[0]?.clientX ?? 0)}
	ontouchend={(event) => {
		const distance = (event.changedTouches[0]?.clientX ?? 0) - touchX;
		if (Math.abs(distance) > 50) move(distance < 0 ? 1 : -1);
	}}
	aria-label="Screenshots of {title}"
	class="m-0 h-dvh max-h-none w-screen max-w-none bg-[#0a0e18] text-[#e7ebf4] backdrop:bg-black/80"
>
	{#if isOpen && current}
		<div class="flex h-full flex-col">
			<div class="flex items-center justify-between px-4 py-2">
				<p class="num text-sm" aria-live="polite">{index + 1} of {images.length}</p>
				<button type="button" onclick={() => dialog.close()} class="rounded-md p-2 hover:bg-white/10"><X class="size-6" aria-hidden="true" /><span class="sr-only">Close</span></button>
			</div>
			<div class="relative flex min-h-0 flex-1 items-center justify-center px-2 sm:px-16">
				{#key current.id}<ProjectImage image={current} alt={alt(current, index)} variant="full" {draft} class="max-h-full max-w-full object-contain" />{/key}
				{#if images.length > 1}
					<button type="button" onclick={() => move(-1)} class="absolute left-2 rounded-md bg-black/60 p-2 hover:bg-black"><ChevronLeft class="size-6" aria-hidden="true" /><span class="sr-only">Previous image</span></button>
					<button type="button" onclick={() => move(1)} class="absolute right-2 rounded-md bg-black/60 p-2 hover:bg-black"><ChevronRight class="size-6" aria-hidden="true" /><span class="sr-only">Next image</span></button>
				{/if}
			</div>
			<div class="flex min-h-16 flex-col items-center gap-2 px-4 py-3">
				{#if current.caption}<p class="text-center text-sm">{current.caption}</p>{/if}
				{#if images.length > 1}
					<div class="flex gap-1">
						{#each images as image, i (image.id)}
							<button type="button" onclick={() => (index = i)} aria-current={i === index} class="p-2"><span class="block size-2 rounded-full {i === index ? 'bg-white' : 'bg-white/35'}"></span><span class="sr-only">Image {i + 1}</span></button>
						{/each}
					</div>
				{/if}
			</div>
		</div>
	{/if}
</dialog>
