<script lang="ts">
	let { class: className = 'size-4' }: { class?: string } = $props();
</script>

<!-- Next to people whose university affiliation an administrator confirmed. Lucide's badge outline, filled. -->
<svg viewBox="0 0 24 24" class="text-verified inline-block shrink-0 {className}" role="img" aria-label="Verified">
	<title>Verified University of Bohol affiliation</title>
	<path fill="currentColor" d="M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76Z" />
	<path fill="none" stroke="#fff" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round" d="m8.4 12.3 2.5 2.5 4.8-5.2" />
</svg>
