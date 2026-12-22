<script lang="ts">
	import type { Snippet } from 'svelte';
	import Note from './Note.svelte';

	let { title, text, message, wide = false, children }: { title: string; text?: string; message?: string | null; wide?: boolean; children: Snippet } = $props();
</script>

<div class="wrap py-10 sm:py-14">
	<div class="panel mx-auto p-6 sm:p-10 {wide ? 'max-w-2xl' : 'max-w-md'}">
		<h1 class="text-2xl">{title}</h1>
		{#if text}<p class="text-muted-foreground mt-1.5">{text}</p>{/if}
		{#if message}<Note tone="error" role="alert" class="mt-5">{message}</Note>{/if}
		<div class="mt-6">{@render children()}</div>
	</div>
</div>
