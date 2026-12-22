<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { data } = $props();
</script>

<svelte:head><title>Tags | UBuild</title><meta name="description" content="Find student projects by technology or topic." /></svelte:head>
<div class="wrap space-y-6 py-8">
	<h1>{data.q ? `Tags matching “${data.q}”` : 'Popular tags'}</h1>
	<form class="flex max-w-md gap-2" role="search"><input type="search" name="q" value={data.q} aria-label="Search tags" placeholder="Search tags" maxlength="40" class="field-input" /><Button type="submit" variant="outline" class="h-10">Search</Button></form>
	{#if data.tags.length}<ul class="flex flex-wrap gap-2">{#each data.tags as tag (tag.slug)}<li><a href="/tags/{tag.slug}" class="bg-card hover:bg-primary hover:text-primary-foreground block rounded-full px-4 py-2 font-semibold">{tag.name}</a></li>{/each}</ul>
	{:else}<EmptyState title="No tags match" />{/if}
</div>
