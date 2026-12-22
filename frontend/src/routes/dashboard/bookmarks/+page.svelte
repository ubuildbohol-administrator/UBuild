<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { data } = $props();
</script>

<svelte:head><title>Bookmarks | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Bookmarks</h1>
	{#if data.projects.length}<ProjectGrid projects={data.projects} level="h2" /><Pagination meta={data.paging} />
	{:else}<EmptyState title="No bookmarks yet" text="Bookmark a project to find it again. Only you can see this list."><Button variant="outline" href="/discover">Explore projects</Button></EmptyState>{/if}
</div>
