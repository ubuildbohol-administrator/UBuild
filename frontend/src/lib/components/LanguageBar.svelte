<script lang="ts">
	import type { Language } from '#lib/types.ts';

	let { languages }: { languages: Language[] } = $props();
	const share = (percent: number) => (percent < 0.05 ? '<0.1%' : `${percent.toFixed(1)}%`);
</script>

<section aria-label="Languages" class="panel p-5">
	<h2 class="mb-3 text-base">Languages</h2>
	<!-- The list below says the same in words. -->
	<div class="mb-3 flex h-2 gap-0.5 overflow-hidden rounded-full" aria-hidden="true">
		{#each languages as { name, percent, color } (name)}<span class="min-w-0.5" style:flex="{percent} 1 0" style:background-color={color}></span>{/each}
	</div>
	<ul class="flex flex-wrap gap-x-4 gap-y-1.5 text-sm">
		{#each languages as { name, percent, color } (name)}
			<li class="inline-flex items-center gap-1.5"><span class="size-2.5 shrink-0 rounded-full" style:background-color={color} aria-hidden="true"></span><span class="font-semibold">{name}</span><span class="num text-muted-foreground">{share(percent)}</span></li>
		{/each}
	</ul>
</section>
