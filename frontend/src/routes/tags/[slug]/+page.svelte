<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import { plural } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>{data.name} projects | UBuild</title><meta name="description" content="Student projects tagged {data.name} at the University of Bohol." /></svelte:head>
<div class="wrap space-y-6 py-8">
	<div><a class="link text-sm" href="/tags">All tags</a><h1 class="mt-1">{data.name}</h1><p class="text-muted-foreground num mt-1">{plural(data.paging.total, 'project')}</p></div>
	{#if data.projects.length}<ProjectGrid projects={data.projects} level="h2" /><Pagination meta={data.paging} />
	{:else}<EmptyState title="No published projects use this tag yet" />{/if}
</div>
