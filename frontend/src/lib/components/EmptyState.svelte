<script lang="ts">
	import type { Snippet } from 'svelte';

	let { title, text, children }: { title: string; text?: string; children?: Snippet } = $props();
</script>

<div class="flex flex-col items-center gap-2 rounded-lg border border-dashed px-6 py-12 text-center">
	<p class="font-semibold">{title}</p>
	{#if text}<p class="text-muted-foreground max-w-md text-sm">{text}</p>{/if}
	{#if children}<div class="mt-3 flex flex-wrap justify-center gap-2">{@render children()}</div>{/if}
</div>
