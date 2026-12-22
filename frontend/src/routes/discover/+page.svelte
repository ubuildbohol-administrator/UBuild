<script lang="ts">
	import { page } from '$app/state';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import SearchFilters from '#lib/components/SearchFilters.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { plural } from '#lib/format.ts';

	let { data } = $props();
	const department = $derived(data.filters.departments.find((d) => d.slug === page.url.searchParams.get('department')));
</script>

<svelte:head>
	<title>{department ? `${department.name} projects` : 'Discover projects'} | UBuild</title>
	<meta name="description" content="Search and filter student projects from every department of the University of Bohol." />
</svelte:head>

<div class="wrap space-y-6 py-8">
	<h1>{department ? department.name : 'Discover projects'}</h1>
	<SearchFilters url={page.url} meta={data.filters} />
	<p class="text-muted-foreground num text-sm" role="status">{plural(data.paging.total, 'project')}</p>
	{#if data.projects.length}
		<ProjectGrid projects={data.projects} level="h2" priority />
		<Pagination meta={data.paging} />
	{:else}
		<EmptyState title="No projects match" text="Try fewer filters or a different word."><Button variant="outline" href="/discover">Clear all filters</Button></EmptyState>
	{/if}
</div>
