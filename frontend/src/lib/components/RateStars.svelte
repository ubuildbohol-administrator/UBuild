<script lang="ts">
	import Star from '@lucide/svelte/icons/star';

	/** Five stars to press. The words beside them say what a number of stars means. */
	let { value, busy = false, onrate }: { value: number; busy?: boolean; onrate: (value: number) => void } = $props();
	const LABELS = ['', 'Poor', 'Fair', 'Good', 'Very good', 'Excellent'];
	let over = $state(0);
	const lit = $derived(over || value);
</script>

<div class="flex items-center" role="group" aria-label="Your rating" onpointerleave={() => (over = 0)}>
	{#each [1, 2, 3, 4, 5] as stars (stars)}
		<button type="button" class="flex size-10 items-center justify-center rounded-full transition-transform active:scale-90" disabled={busy} aria-pressed={value === stars} aria-label="{stars} {stars === 1 ? 'star' : 'stars'}, {LABELS[stars]}" onpointerenter={(e) => e.pointerType === 'mouse' && (over = stars)} onclick={() => onrate(stars)}>
			<Star class="size-7 transition-colors {stars <= lit ? 'fill-gold text-gold' : 'text-input'}" aria-hidden="true" />
		</button>
	{/each}
	<span class="text-muted-foreground ml-2 text-sm" aria-hidden="true">{LABELS[lit]}</span>
</div>
