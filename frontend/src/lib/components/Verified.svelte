<script lang="ts">
	let { class: className = 'size-4', pioneer = false, ceo = false }: { class?: string; pioneer?: boolean; ceo?: boolean } = $props();
	const label = $derived(ceo ? 'CEO of UBuild' : pioneer ? 'Verified, one of the first 20 builders' : 'Verified');
</script>

<!-- The usual mark is Lucide's badge outline, filled. The first 20 builders carry a seal with twelve points and a gold rim. One account, UBuild's own, carries a gold sunburst with a crown. -->
<svg viewBox="0 0 24 24" class="text-verified inline-block shrink-0 {className}" role="img" aria-label={label}>
	<title>{label}</title>
	{#if ceo}
		<path fill="var(--gold)" d="M12.00 0.80L13.89 2.49L16.29 1.65L17.39 3.93L19.92 4.08L20.07 6.61L22.35 7.71L21.51 10.11L23.20 12.00L21.51 13.89L22.35 16.29L20.07 17.39L19.92 19.92L17.39 20.07L16.29 22.35L13.89 21.51L12.00 23.20L10.11 21.51L7.71 22.35L6.61 20.07L4.08 19.92L3.93 17.39L1.65 16.29L2.49 13.89L0.80 12.00L2.49 10.11L1.65 7.71L3.93 6.61L4.08 4.08L6.61 3.93L7.71 1.65L10.11 2.49Z" />
		<circle cx="12" cy="12" r="8.6" fill="var(--pioneer)" />
		<path fill="var(--gold)" stroke="var(--gold)" stroke-width="0.9" stroke-linejoin="round" d="M7.6 14.3 6.7 9.3 9.7 11.3 12 7.6 14.3 11.3 17.3 9.3 16.4 14.3ZM7.8 16.4H16.2" />
	{:else if pioneer}<path fill="var(--pioneer)" stroke="var(--pioneer-rim)" stroke-width="1.9" stroke-linejoin="round" d="M12.00 1.90L14.15 3.98L17.05 3.25L17.87 6.13L20.75 6.95L20.02 9.85L22.10 12.00L20.02 14.15L20.75 17.05L17.87 17.87L17.05 20.75L14.15 20.02L12.00 22.10L9.85 20.02L6.95 20.75L6.13 17.87L3.25 17.05L3.98 14.15L1.90 12.00L3.98 9.85L3.25 6.95L6.13 6.13L6.95 3.25L9.85 3.98Z" />
	{:else}<path fill="currentColor" d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76Z" />{/if}
	{#if !ceo}<path fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" d="m8.4 12.3 2.5 2.5 4.8-5.2" />{/if}
</svg>
