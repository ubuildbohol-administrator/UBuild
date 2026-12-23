<script lang="ts">
	import Search from '@lucide/svelte/icons/search';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';

	/** Status tabs and an optional name search, both kept in the address. */
	type Props = { param?: string; options: [string, string][]; search?: string };
	let { param = 'status', options, search }: Props = $props();
	const current = $derived(page.url.searchParams.get(param) ?? '');
	const q = $derived(page.url.searchParams.get('q') ?? '');
	const href = (value: string, text = q) => {
		const next = new URLSearchParams();
		if (value) next.set(param, value);
		if (text) next.set('q', text);
		return `${page.url.pathname}${next.size ? `?${next}` : ''}`;
	};
	let timer: ReturnType<typeof setTimeout>;
	function type(event: Event & { currentTarget: HTMLInputElement }) {
		const text = event.currentTarget.value.trim();
		clearTimeout(timer);
		timer = setTimeout(() => goto(href(current, text), { reset: false, replace: true }), 250);
	}
	// Leaving the page while a search is on its way must not bring it back.
	$effect(() => () => clearTimeout(timer));
</script>

<div class="space-y-3">
	{#if search}
		<form class="relative max-w-md" role="search" onsubmit={() => clearTimeout(timer)}>
			{#if current}<input type="hidden" name={param} value={current} />{/if}
			<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-4 size-4.5 -translate-y-1/2" aria-hidden="true" />
			<input type="search" name="q" value={q} oninput={type} autocomplete="off" aria-label={search} placeholder={search} maxlength="100" class="field-input field-soft !pl-11" />
		</form>
	{/if}
	{#if options.length}
		<nav class="flex flex-wrap gap-1.5" aria-label="Filter">
			{#each options as [value, label] (value)}<a href={href(value)} aria-current={current === value ? 'page' : undefined} class="bg-card aria-[current]:bg-primary aria-[current]:text-primary-foreground shadow-lift flex h-9 items-center rounded-full px-4 text-sm font-semibold">{label}</a>{/each}
		</nav>
	{/if}
</div>
