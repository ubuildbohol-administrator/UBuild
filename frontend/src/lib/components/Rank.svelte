<script lang="ts">
	let { rank }: { rank: number } = $props();
	const MEDALS: Record<number, [string, string]> = { 1: ['#f2b632', 'Gold'], 2: ['#b6bfce', 'Silver'], 3: ['#c98a56', 'Bronze'] };
	const medal = $derived(MEDALS[rank]);
</script>

{#if medal}
	<span class="num inline-flex size-9 shrink-0 items-center justify-center rounded-full text-base font-bold text-gold-foreground" style:background={medal[0]}>
		{rank}<span class="sr-only">, {medal[1]}</span>
	</span>
{:else}
	<span class="num text-muted-foreground inline-flex size-9 shrink-0 items-center justify-center text-base font-semibold">{rank}</span>
{/if}
