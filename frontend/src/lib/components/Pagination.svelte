<script lang="ts">
	import { page } from '$app/state';
	import type { PageMeta } from '#lib/types.ts';
	import { Button } from './ui/button/index.ts';

	let { meta }: { meta: PageMeta } = $props();
	const pages = $derived(Math.max(1, Math.ceil(meta.total / meta.per_page)));
	const href = (n: number) => {
		const search = new URLSearchParams(page.url.search);
		if (n > 1) search.set('page', String(n));
		else search.delete('page');
		return `${page.url.pathname}${search.size ? `?${search}` : ''}`;
	};
</script>

{#if pages > 1}
	<nav class="flex items-center justify-center gap-4 pt-2" aria-label="Pages">
		<Button variant="outline" href={href(meta.page - 1)} disabled={meta.page <= 1} rel="prev">Previous</Button>
		<span class="num text-muted-foreground text-sm">Page {meta.page} of {pages}</span>
		<Button variant="outline" href={href(meta.page + 1)} disabled={meta.page >= pages} rel="next">Next</Button>
	</nav>
{/if}
