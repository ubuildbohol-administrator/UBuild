<script lang="ts">
	import { page } from '$app/state';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import MyProjectRow from '#lib/components/MyProjectRow.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import type { MyProject } from '#lib/types.ts';

	let { data } = $props();
	const VIEWS: [string, string, (p: MyProject) => boolean][] = [
		['', 'All', () => true],
		['drafts', 'Drafts', (p) => p.state === 'draft' || p.working_state === 'draft'],
		['pending', 'Pending review', (p) => p.state === 'pending_review' || p.working_state === 'pending'],
		['changes', 'Changes requested', (p) => p.state === 'rejected' || p.working_state === 'rejected'],
		['published', 'Published', (p) => p.state === 'published'],
		['collaborations', 'Collaborations', (p) => !p.is_owner],
		['archived', 'Archived', (p) => p.state === 'archived']
	];
	const view = $derived(VIEWS.find(([key]) => key === (page.url.searchParams.get('show') ?? '')) ?? VIEWS[0]!);
	const shown = $derived(data.projects.filter(view[2]));
</script>

<svelte:head><title>My projects | UBuild</title></svelte:head>
<div class="space-y-5">
	<div class="flex flex-wrap items-center justify-between gap-3"><h1>My projects</h1><Button href="/submit">Submit a project</Button></div>
	<nav class="flex flex-wrap gap-1.5" aria-label="Filter projects">
		{#each VIEWS as [key, label, test] (key)}
			<a href="/dashboard/projects{key ? `?show=${key}` : ''}" aria-current={view[0] === key ? 'page' : undefined} class="bg-card aria-[current]:border-primary aria-[current]:text-primary num rounded-sm border px-2.5 py-1 text-sm font-semibold">{label} {data.projects.filter(test).length}</a>
		{/each}
	</nav>
	{#if shown.length}<ul class="panel divide-y">{#each shown as project (project.id)}<MyProjectRow {project} />{/each}</ul>
	{:else}<EmptyState title={data.projects.length ? 'Nothing here' : 'No projects yet'}><Button variant="outline" href="/submit">Start a draft</Button></EmptyState>{/if}
</div>
