<script lang="ts">
	import { refreshAll } from '$app/navigation';

	let { until, label }: { until: string; label: string } = $props();
	const end = $derived(new Date(until).getTime());
	let now = $state(Date.now());
	const minutes = $derived(Math.max(0, Math.ceil((end - now) / 60_000)));
	const parts = $derived([
		[Math.floor(minutes / 1440), 'd'],
		[Math.floor(minutes / 60) % 24, 'h'],
		[minutes % 60, 'm']
	] as const);

	$effect(() => {
		const timer = setInterval(() => {
			now = Date.now();
			if (now >= end) {
				clearInterval(timer);
				// Spread out, so every open page does not ask at the same second.
				setTimeout(refreshAll, 2000 + Math.random() * 15_000);
			}
		}, 10_000);
		return () => clearInterval(timer);
	});
</script>

<p class="num text-sm"><span class="text-muted-foreground">{label}</span> <time datetime={until} class="ml-1 text-lg font-bold">{#each parts as [value, unit] (unit)}<span class="mr-1.5">{value}{unit}</span>{/each}</time></p>
