<script lang="ts">
	import { page } from '$app/state';
	import CreatorCard from '#lib/components/CreatorCard.svelte';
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
	{#if data.people?.data.length}
		<section aria-labelledby="people" class="panel p-5">
			<div class="mb-4 flex items-baseline justify-between gap-4"><h2 id="people" class="text-lg">People</h2>{#if data.people.meta.total > 3}<a class="link text-sm" href="/people?q={encodeURIComponent(page.url.searchParams.get('q') ?? '')}">See all {data.people.meta.total}</a>{/if}</div>
			<ul class="grid gap-x-8 gap-y-4 md:grid-cols-2 lg:grid-cols-3">{#each data.people.data.slice(0, 3) as person (person.id)}<li class="min-w-0"><CreatorCard {person} /></li>{/each}</ul>
		</section>
	{/if}
	<p class="text-muted-foreground num text-sm" role="status">{plural(data.paging.total, 'project')}</p>
	{#if data.projects.length}
		<ProjectGrid projects={data.projects} level="h2" priority />
		<Pagination meta={data.paging} />
	{:else}
		<EmptyState title="No projects match" text="Try fewer filters or a different word."><Button variant="outline" href="/discover">Clear all filters</Button></EmptyState>
	{/if}
</div>
