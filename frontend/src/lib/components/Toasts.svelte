<script lang="ts">
	import X from '@lucide/svelte/icons/x';
	import { fly } from 'svelte/transition';
	import { dismiss, toasts } from '#lib/toast.svelte.ts';
</script>

<div class="pointer-events-none fixed inset-x-4 bottom-4 z-[60] flex flex-col items-end gap-2" role="region" aria-label="Messages" aria-live="polite">
	{#each toasts as toast (toast.id)}
		<div
			transition:fly={{ y: 12, duration: 160 }}
			class="panel pointer-events-auto flex w-full max-w-sm items-start gap-3 border-l-4 p-3 text-sm shadow-lg {toast.tone === 'error' ? 'border-l-destructive' : 'border-l-success'}"
		>
			<p class="flex-1">{toast.text}</p>
			<button type="button" onclick={() => dismiss(toast.id)} class="text-muted-foreground hover:text-foreground -m-1 p-1"><X class="size-4" aria-hidden="true" /><span class="sr-only">Close message</span></button>
		</div>
	{/each}
</div>
