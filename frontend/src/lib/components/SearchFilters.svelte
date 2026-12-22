<script lang="ts">
	import Search from '@lucide/svelte/icons/search';
	import X from '@lucide/svelte/icons/x';
	import { goto } from '$app/navigation';
	import { DEV_STATUS } from '#lib/format.ts';
	import type { Meta } from '#lib/types.ts';
	import { Button } from './ui/button/index.ts';

	let { url, meta }: { url: Pick<URL, 'pathname' | 'search'> & { searchParams: Pick<URLSearchParams, 'get' | typeof Symbol.iterator> }; meta: Meta } = $props();
	let form: HTMLFormElement;
	let timer: ReturnType<typeof setTimeout>;

	const get = (key: string) => url.searchParams.get(key) ?? '';
	const tags = $derived(get('tags').split(',').filter(Boolean));
	const active = $derived(['q', 'department', 'category', 'status', 'type', 'tags'].some(get));
	const selects = $derived([
		{ name: 'department', label: 'Department', all: 'All departments', options: meta.departments.map((d) => [d.slug, d.name]) },
		{ name: 'category', label: 'Category', all: 'All categories', options: meta.categories.map((c) => [c.slug, c.name]) },
		{ name: 'status', label: 'Status', all: 'Any status', options: Object.entries(DEV_STATUS) },
		{ name: 'type', label: 'Type', all: 'Individual or team', options: [['individual', 'Individual'], ['team', 'Team']] }
	]);
	const sorts = $derived([
		...(get('q') ? [['', 'Best match'], ['recent', 'Recently published']] : [['', 'Recently published']]),
		['trending', 'Trending this week'],
		['votes', 'Most voted'],
		['rating', 'Highest rated'],
		['oldest', 'Oldest']
	]);

	/** The address holds every filter, so results can be shared and the back button works. */
	function apply(replace = false) {
		clearTimeout(timer);
		const search = new URLSearchParams();
		for (const [key, value] of new FormData(form)) if (typeof value === 'string' && value.trim()) search.set(key, value.trim());
		const target = `/discover${search.size ? `?${search}` : ''}`;
		if (target !== url.pathname + url.search) goto(target, { reset: false, replace });
	}
	function type() {
		clearTimeout(timer);
		timer = setTimeout(() => apply(true), 300);
	}
</script>

<form bind:this={form} action="/discover" class="space-y-3" role="search" onsubmit={(event) => { event.preventDefault(); apply(); }}>
	<div class="flex gap-2">
		<div class="relative flex-1">
			<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2" aria-hidden="true" />
			<input type="search" name="q" value={get('q')} oninput={type} maxlength="100" aria-label="Search projects" placeholder="Search by title, tag, person or description" class="field-input field-soft !min-h-12 !pl-12" />
		</div>
		<noscript><button class="field-input">Search</button></noscript>
	</div>
	<div class="grid grid-cols-2 gap-2 md:grid-cols-5">
		{#each selects as select (select.name)}
			<select name={select.name} aria-label={select.label} value={get(select.name)} onchange={() => apply()} class="field-input field-soft truncate">
				<option value="">{select.all}</option>
				{#each select.options as [value, label] (value)}<option {value}>{label}</option>{/each}
			</select>
		{/each}
		<select name="sort" aria-label="Sort by" value={get('sort')} onchange={() => apply()} class="field-input field-soft col-span-2 truncate md:col-span-1">
			{#each sorts as [value, label] (value)}<option {value}>{label}</option>{/each}
		</select>
	</div>
	<input type="hidden" name="tags" value={get('tags')} />
	{#if active}
		<div class="flex flex-wrap items-center gap-2">
			{#each tags as tag (tag)}
				{const rest = $derived(new URLSearchParams([...url.searchParams].filter(([k]) => k !== 'page').map(([k, v]) => [k, k === 'tags' ? tags.filter((t) => t !== tag).join(',') : v]).filter(([, v]) => v)))}
				<a href="/discover?{rest}" data-sveltekit-reset="off" class="bg-muted inline-flex items-center gap-1 rounded-full px-3 py-1 text-sm hover:underline">{tag}<X class="size-3.5" aria-hidden="true" /><span class="sr-only">Remove this tag filter</span></a>
			{/each}
			<Button variant="ghost" size="sm" href="/discover">Clear all filters</Button>
		</div>
	{/if}
</form>
