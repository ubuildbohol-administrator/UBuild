<script lang="ts">
	import type { Snippet } from 'svelte';
	import tall from '#lib/assets/build-tall.webp';
	import wide from '#lib/assets/build-wide.webp';
	import Note from './Note.svelte';

	/** A form beside the picture of the U being built. On phones the picture is on top and the form slides over it. */
	let { title, text, message, children }: { title: string; text?: string; message?: string | null; children: Snippet } = $props();
</script>

<div class="mx-auto grid max-w-[76rem] lg:grid-cols-[minmax(0,1fr)_minmax(0,1.05fr)] lg:gap-4 lg:px-6 lg:pb-6">
	<div class="relative h-56 overflow-hidden sm:h-72 lg:sticky lg:top-18 lg:order-2 lg:h-[calc(100dvh-6rem)] lg:max-h-[60rem] lg:min-h-[34rem] lg:self-start lg:rounded-xl">
		<picture><source media="(min-width: 64rem)" srcset={tall} width="1200" height="1500" /><img src={wide} alt="" width="1400" height="760" fetchpriority="high" class="art bg-block size-full object-cover" /></picture>
		<p class="absolute inset-x-0 bottom-0 hidden bg-linear-to-t from-[#0b1a55] to-transparent px-10 pt-32 pb-10 text-4xl leading-tight font-bold tracking-tight text-balance text-white lg:block">Every project adds a block.</p>
	</div>
	<div class="bg-card relative -mt-9 rounded-t-[1.75rem] px-5 pt-6 pb-8 sm:px-10 lg:mt-0 lg:flex lg:flex-col lg:justify-center lg:rounded-xl lg:px-12 lg:py-14">
		<div class="mx-auto w-full max-w-lg">
			<h1 class="text-3xl lg:text-4xl">{title}</h1>
			{#if text}<p class="text-muted-foreground mt-2 text-base">{text}</p>{/if}
			{#if message}<Note tone="error" role="alert" class="mt-5">{message}</Note>{/if}
			<div class="mt-5 lg:mt-7">{@render children()}</div>
		</div>
	</div>
</div>

<style>
	/* The scene settles into place once, when it opens. */
	.art {
		animation: settle 1.1s cubic-bezier(0.2, 0.8, 0.3, 1);
	}
	@keyframes settle {
		from {
			transform: scale(1.06);
		}
	}
</style>
