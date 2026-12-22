<script lang="ts">
	import { page } from '$app/state';
	import { Button } from './ui/button/index.ts';

	/** Status tabs and an optional name search, both kept in the address. */
	type Props = { param?: string; options: [string, string][]; search?: string };
	let { param = 'status', options, search }: Props = $props();
	const current = $derived(page.url.searchParams.get(param) ?? '');
	const q = $derived(page.url.searchParams.get('q') ?? '');
	const href = (value: string) => {
		const next = new URLSearchParams();
		if (value) next.set(param, value);
		if (q) next.set('q', q);
		return `${page.url.pathname}${next.size ? `?${next}` : ''}`;
	};
</script>

<div class="flex flex-wrap items-center justify-between gap-3">
	{#if options.length}
		<nav class="flex flex-wrap gap-1.5" aria-label="Filter">
			{#each options as [value, label] (value)}<a href={href(value)} aria-current={current === value ? 'page' : undefined} class="bg-card aria-[current]:bg-primary aria-[current]:text-primary-foreground shadow-lift flex h-9 items-center rounded-full px-4 text-sm font-semibold">{label}</a>{/each}
		</nav>
	{/if}
	{#if search}
		<form class="flex gap-2" role="search">
			{#if current}<input type="hidden" name={param} value={current} />{/if}
			<input type="search" name="q" value={q} aria-label={search} placeholder={search} maxlength="100" class="field-input !min-h-9 !py-1.5" /><Button type="submit" variant="outline">Search</Button>
		</form>
	{/if}
</div>
