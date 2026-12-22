<script lang="ts">
	import { onMount } from 'svelte';
	import { fly } from 'svelte/transition';
	import { afterNavigate } from '$app/navigation';
	import { install, isApple, later, maybeOffer, startInstall, watchInstall } from '#lib/install.svelte.ts';
	import { Button } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	let visits = 0;
	onMount(watchInstall);
	afterNavigate(() => void (++visits === 3 && maybeOffer()));
	const steps = $derived(
		install.steps && isApple()
			? ['Open UBuild in Safari, if you are not there already.', 'Tap the Share button, the square with an arrow.', 'Choose Add to Home Screen, then Add.']
			: ['Open UBuild in Chrome, if you are not there already.', 'Tap the three dots at the top right.', 'Choose Add to Home screen, then Install.']
	);
</script>

{#if install.offer}
	<div transition:fly={{ y: 24, duration: 220 }} class="bg-card fixed inset-x-3 bottom-[calc(var(--tabs)+0.75rem)] z-50 mx-auto flex max-w-md items-center gap-3 rounded-xl border p-3 shadow-xl" role="region" aria-label="Install UBuild">
		<img src="/icons/icon-192.png" alt="" width="48" height="48" class="size-12" />
		<div class="min-w-0 flex-1"><p class="font-semibold">Get the UBuild app</p><p class="text-muted-foreground text-sm">Full screen, from your home screen.</p></div>
		<div class="flex flex-col items-stretch gap-1"><Button size="sm" onclick={startInstall}>Install</Button><Button size="sm" variant="ghost" onclick={later}>Not now</Button></div>
	</div>
{/if}
<Dialog.Root bind:open={install.steps}>
	<Dialog.Content>
		<Dialog.Header><Dialog.Title>Put UBuild on your home screen</Dialog.Title><Dialog.Description>It then opens full screen, like any other app.</Dialog.Description></Dialog.Header>
		<ol class="space-y-3">{#each steps as step, i (step)}<li class="flex items-center gap-3"><span class="bg-primary text-primary-foreground num flex size-7 shrink-0 items-center justify-center rounded-full text-sm font-semibold" aria-hidden="true">{i + 1}</span>{step}</li>{/each}</ol>
	</Dialog.Content>
</Dialog.Root>
