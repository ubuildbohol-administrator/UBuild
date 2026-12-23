<script lang="ts">
	let { class: className = 'size-4', pioneer = false }: { class?: string; pioneer?: boolean } = $props();
	const label = $derived(pioneer ? 'Verified, one of the first 20 builders' : 'Verified');
</script>

<!-- The usual mark is Lucide's badge outline, filled. The first 20 builders carry a seal with twelve points and a gold rim. -->
<svg viewBox="0 0 24 24" class="text-verified inline-block shrink-0 {className}" role="img" aria-label={label}>
	<title>{label}</title>
	{#if pioneer}<path fill="var(--pioneer)" stroke="var(--pioneer-rim)" stroke-width="1.9" stroke-linejoin="round" d="M12.00 1.90L14.15 3.98L17.05 3.25L17.87 6.13L20.75 6.95L20.02 9.85L22.10 12.00L20.02 14.15L20.75 17.05L17.87 17.87L17.05 20.75L14.15 20.02L12.00 22.10L9.85 20.02L6.95 20.75L6.13 17.87L3.25 17.05L3.98 14.15L1.90 12.00L3.98 9.85L3.25 6.95L6.13 6.13L6.95 3.25L9.85 3.98Z" />
	{:else}<path fill="currentColor" d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76Z" />{/if}
	<path fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" d="m8.4 12.3 2.5 2.5 4.8-5.2" />
</svg>
