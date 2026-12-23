<script lang="ts">
	import Star from '@lucide/svelte/icons/star';
	import { plural } from '#lib/format.ts';

	/** `bare` leaves out the number, for one person's whole stars. */
	let { rating, count, size = 'size-4', bare = false }: { rating: number | null | undefined; count?: number; size?: string; bare?: boolean } = $props();
</script>

{#if rating}
	<span class="inline-flex items-center gap-1.5">
		<span class="relative inline-flex" role="img" aria-label="Rated {rating.toFixed(1)} out of 5">
			{#each { length: 5 } as _, i (i)}<Star class="{size} text-input" aria-hidden="true" />{/each}
			<span class="absolute inset-0 flex overflow-hidden" style:width="{(rating / 5) * 100}%" aria-hidden="true">
				{#each { length: 5 } as _, i (i)}<Star class="{size} fill-gold text-gold shrink-0" />{/each}
			</span>
		</span>
		{#if !bare}<span class="num font-semibold">{rating.toFixed(1)}</span>{/if}
		{#if count !== undefined}<span class="text-muted-foreground num">{plural(count, 'rating')}</span>{/if}
	</span>
{:else}
	<span class="text-muted-foreground">No ratings yet</span>
{/if}
