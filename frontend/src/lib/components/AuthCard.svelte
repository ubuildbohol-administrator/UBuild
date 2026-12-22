<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, text, message, wide = false, children }: { title: string; text?: string; message?: string | null; wide?: boolean; children: Snippet } = $props();
</script>

<div class="wrap py-10 sm:py-14">
	<div class="panel mx-auto p-5 sm:p-8 {wide ? 'max-w-2xl' : 'max-w-md'}">
		<h1 class="text-2xl">{title}</h1>
		{#if text}<p class="text-muted-foreground mt-1.5">{text}</p>{/if}
		{#if message}<p class="border-destructive bg-muted mt-4 rounded-sm border-l-4 px-3 py-2 text-sm font-medium" role="alert">{message}</p>{/if}
		<div class="mt-6">{@render children()}</div>
	</div>
</div>
