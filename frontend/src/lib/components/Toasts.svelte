<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import CircleAlert from '@lucide/svelte/icons/circle-alert';
	import X from '@lucide/svelte/icons/x';
	import { fly } from 'svelte/transition';
	import { dismiss, toasts } from '#lib/toast.svelte.ts';
</script>

<div class="pointer-events-none fixed inset-x-4 bottom-[calc(var(--tabs)+1.5rem)] max-lg:bottom-[calc(var(--tabs)+0.75rem)] z-[60] flex flex-col items-center gap-2" role="region" aria-label="Messages" aria-live="polite">
	{#each toasts as toast (toast.id)}
		{const Icon = $derived(toast.tone === 'error' ? CircleAlert : Check)}
		<div transition:fly={{ y: 16, duration: 180 }} class="bg-foreground text-background pointer-events-auto flex max-w-md items-center gap-3 rounded-3xl py-2.5 pr-2.5 pl-3 text-sm font-medium shadow-xl">
			<span class="text-card flex size-7 shrink-0 items-center justify-center rounded-full" style:background={toast.tone === 'error' ? 'var(--destructive)' : 'var(--success)'}><Icon class="size-4" strokeWidth={2.75} aria-hidden="true" /></span>
			<p class="min-w-0 flex-1">{toast.text}</p>
			{#if toast.href}<a href={toast.href} onclick={() => dismiss(toast.id)} class="rounded-full px-2 py-1 font-bold underline underline-offset-4">Open</a>{/if}
			<button type="button" onclick={() => dismiss(toast.id)} class="flex size-8 shrink-0 items-center justify-center rounded-full opacity-70 transition-opacity hover:opacity-100"><X class="size-4" aria-hidden="true" /><span class="sr-only">Close message</span></button>
		</div>
	{/each}
</div>
