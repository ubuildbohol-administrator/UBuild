<script lang="ts">
	import Monitor from '@lucide/svelte/icons/monitor';
	import Moon from '@lucide/svelte/icons/moon';
	import Sun from '@lucide/svelte/icons/sun';

	import { page } from '$app/state';
	import { look } from '#lib/look.svelte.ts';
	import { SEASONS, type Season } from '#lib/seasons.ts';

	const THEMES = [
		['light', 'Light', Sun],
		['dark', 'Dark', Moon],
		['system', 'Device', Monitor]
	] as const;
	let theme = $state('system');
	$effect(() => {
		theme = document.documentElement.dataset.theme ?? 'system';
	});
	// The bar around the clock and battery follows the chosen theme too.
	$effect(() => {
		for (const meta of document.querySelectorAll<HTMLMetaElement>('meta[name="theme-color"]')) {
			const dark = theme === 'system' ? meta.media.includes('dark') : theme === 'dark';
			meta.content = SEASONS[look.chosen ?? (page.data.season as Season | undefined) ?? 'none'].bar[dark ? 1 : 0];
		}
	});
	function choose(value: string) {
		theme = value;
		document.documentElement.dataset.theme = value;
		document.cookie = `theme=${value}; path=/; max-age=31536000; samesite=lax`;
	}
</script>

<div class="flex rounded-md border p-0.5" role="group" aria-label="Color theme">
	{#each THEMES as [value, label, Icon] (value)}
		<button type="button" onclick={() => choose(value)} aria-pressed={theme === value} title={label} class="rounded-sm p-1.5 {theme === value ? 'bg-muted text-foreground' : 'text-muted-foreground hover:text-foreground'}">
			<Icon class="size-4" aria-hidden="true" /><span class="sr-only">{label}</span>
		</button>
	{/each}
</div>
