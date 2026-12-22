<script lang="ts">
	import type { Snippet } from 'svelte';

	/** Label, control, hint and error, wired together for screen readers. */
	type Control = { id: string; 'aria-invalid': 'true' | undefined; 'aria-describedby': string | undefined };
	type Props = { id: string; label: string; hint?: string; error?: string; optional?: boolean; class?: string; children: Snippet<[Control]> };
	let { id, label, hint, error, optional = false, class: className = '', children }: Props = $props();
	const described = $derived([hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined);
</script>

<div class="space-y-1.5 {className}">
	<label for={id} class="block text-sm font-semibold">{label}{#if optional}<span class="text-muted-foreground font-normal ml-1">(optional)</span>{/if}</label>
	{@render children({ id, 'aria-invalid': error ? 'true' : undefined, 'aria-describedby': described })}
	{#if hint}<p id="{id}-hint" class="text-muted-foreground text-sm">{hint}</p>{/if}
	{#if error}<p id="{id}-error" class="text-destructive text-sm font-medium">{error}</p>{/if}
</div>
