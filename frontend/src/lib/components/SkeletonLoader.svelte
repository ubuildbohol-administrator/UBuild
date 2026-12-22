<script lang="ts">
	let { rows = 3, label = 'Loading' }: { rows?: number; label?: string } = $props();
</script>

<div role="status" class="space-y-4">
	<span class="sr-only">{label}</span>
	{#each { length: rows } as _, i (i)}
		<div class="flex animate-pulse gap-3" aria-hidden="true">
			<div class="bg-muted size-8 rounded-full"></div>
			<div class="flex-1 space-y-2 pt-1"><div class="bg-muted h-3 w-1/4 rounded-md"></div><div class="bg-muted h-3 w-4/5 rounded-md"></div></div>
		</div>
	{/each}
</div>
