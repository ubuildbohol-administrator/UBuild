<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { enhance } from '$app/forms';
	import Countdown from '#lib/components/Countdown.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import ProjectTile from '#lib/components/ProjectTile.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
	const senate = $derived(data.senate);
</script>

<svelte:head><title>Senate | UBuild</title></svelte:head>
<div class="space-y-6">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1>Senate</h1>
			<p class="text-muted-foreground mt-1 max-w-xl">Vote for the project that deserves next week’s <a class="link" href="/spotlight">Spotlight billboard</a>. You can change your vote until Sunday night.</p>
		</div>
		<Countdown until={senate.closes_at} label="Vote closes in" />
	</div>

	<section class="panel p-5" aria-labelledby="choice">
		<div class="flex flex-wrap items-baseline justify-between gap-x-4"><h2 id="choice" class="text-base">Your vote this week</h2><p class="num text-muted-foreground text-sm">{senate.voted} of {senate.senators.length} senators voted</p></div>
		{#if senate.choice}
			<div class="mt-4 flex items-center gap-4"><ProjectTile project={senate.choice} class="size-14" /><div class="min-w-0"><a class="block truncate text-lg font-semibold hover:underline" href="/projects/{senate.choice.slug}">{senate.choice.title}</a><p class="text-muted-foreground truncate text-sm">{senate.choice.creator.name}</p></div></div>
		{:else}<p class="mt-2">{senate.seated ? 'You have not voted yet. Choose a project below.' : 'You do not hold a seat, so you can only follow the vote.'}</p>{/if}
		<p class="text-muted-foreground mt-4 text-sm">Votes are secret. The count per project stays closed until the winner goes up on Monday.</p>
	</section>

	{#if senate.seated}
		<section class="space-y-4" aria-labelledby="projects">
			<h2 id="projects">Choose a project</h2>
			<ListFilter options={[]} search="Search projects" />
			{#if data.projects.length}
				<ul class="panel divide-y overflow-hidden">
					{#each data.projects as project (project.id)}
						{const mine = $derived(project.team.some((m) => m.person.id === data.me.person.id))}
						<li class="flex items-center gap-4 px-4 py-4 sm:px-5">
							<ProjectTile {project} class="size-12" />
							<div class="min-w-0 flex-1"><a class="block truncate font-semibold hover:underline" href="/projects/{project.slug}">{project.title}</a><p class="text-muted-foreground truncate text-sm">{project.creator.name}, {project.department.abbr}</p></div>
							{#if mine}<span class="text-muted-foreground text-sm">Your project</span>
							{:else if senate.choice?.id === project.id}<span class="text-primary inline-flex items-center gap-1.5 text-sm font-semibold"><Check class="size-4" aria-hidden="true" />Your vote</span>
							{:else}<form method="POST" use:enhance={submit({ success: `Your vote is for ${project.title}.` })}><input type="hidden" name="project" value={project.id} /><Button type="submit" variant="outline" size="sm">Vote<span class="sr-only"> for {project.title}</span></Button></form>{/if}
						</li>
					{/each}
				</ul>
				<Pagination meta={data.paging} />
			{:else}<EmptyState title="No projects match" />{/if}
		</section>
	{/if}
</div>
