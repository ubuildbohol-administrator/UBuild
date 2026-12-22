<script lang="ts">
	import type { Component, Snippet } from 'svelte';

	let { title, text, icon: Icon, children }: { title: string; text?: string; icon?: Component; children?: Snippet } = $props();
</script>

<div class="panel flex flex-col items-center gap-1.5 px-6 py-14 text-center">
	{#if Icon}<span class="app-icon bg-muted text-muted-foreground mb-3 flex size-14 items-center justify-center" aria-hidden="true"><Icon /></span>{/if}
	<p class="text-base font-semibold">{title}</p>
	{#if text}<p class="text-muted-foreground max-w-md text-sm">{text}</p>{/if}
	{#if children}<div class="mt-4 flex flex-wrap justify-center gap-2">{@render children()}</div>{/if}
</div>
