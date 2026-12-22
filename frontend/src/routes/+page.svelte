<script lang="ts">
	import Avatar from '#lib/components/Avatar.svelte';
	import DepartmentBadge from '#lib/components/DepartmentBadge.svelte';
	import DepartmentIcon from '#lib/components/DepartmentIcon.svelte';
	import DepartmentList from '#lib/components/DepartmentList.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import LeaderboardItem from '#lib/components/LeaderboardItem.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import ProjectImage from '#lib/components/ProjectImage.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { count, DEV_STATUS } from '#lib/format.ts';

	let { data } = $props();
	const home = $derived(data.home);
	const stats = $derived([
		[home.stats.projects, 'Projects published'],
		[home.stats.creators, 'Verified creators'],
		[home.stats.departments, 'Departments building'],
		[home.stats.votes, 'Votes cast']
	] as const);
</script>

<svelte:head>
	<title>UBuild | Student projects at the University of Bohol</title>
	<meta name="description" content="Explore innovations, engineering projects, and creative works built by the University of Bohol community." />
</svelte:head>

<section class="drafting border-b">
	<div class="wrap grid items-center gap-10 py-12 lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1fr)] lg:py-16">
		<div>
			<h1 class="max-w-xl text-3xl sm:text-4xl lg:text-[2.75rem] lg:leading-[1.1]">Discover what UB students are building.</h1>
			<p class="text-muted-foreground mt-4 max-w-lg text-base sm:text-lg">Explore innovations, engineering projects, and creative works built by the University of Bohol community.</p>
			<div class="mt-7 flex flex-wrap gap-3">
				<Button href="/discover" size="lg">Explore Projects</Button>
				<Button href="/submit" size="lg" variant="outline">Submit a Project</Button>
			</div>
		</div>
		{#if home.featured}
			{const project = $derived(home.featured)}
			<article class="title-block relative" aria-labelledby="featured">
				<div class="!p-0">
					{#if project.cover}<ProjectImage image={project.cover} alt="" priority sizes="(min-width: 1024px) 560px, 100vw" class="aspect-video w-full object-cover" />
					{:else}<div class="drafting text-dept flex aspect-[5/2] items-center justify-center" style:--dept={project.department.color}><DepartmentIcon name={project.department.icon} class="size-16 opacity-60" /></div>{/if}
				</div>
				<div>
					<p class="text-muted-foreground text-xs">Featured project</p>
					<h2 id="featured"><a href="/projects/{project.slug}" class="after:absolute after:inset-0 hover:underline">{project.title}</a></h2>
					<p class="text-muted-foreground mt-1 text-sm">{project.short_description}</p>
				</div>
				<!-- The strip of labelled cells along the bottom of a drawing sheet. -->
				<dl class="grid !p-0 text-sm sm:grid-cols-3 [&>div]:px-4 [&>div]:py-2.5 [&>div+div]:border-t sm:[&>div+div]:border-t-0 sm:[&>div+div]:border-l">
					<div class="min-w-0"><dt class="text-muted-foreground text-xs">Built by</dt><dd class="flex items-center gap-1.5"><Avatar person={project.creator} class="size-5 text-[0.5rem]" /><span class="truncate font-semibold">{project.creator.name}</span></dd></div>
					<div><dt class="text-muted-foreground mb-0.5 text-xs">Department</dt><dd><DepartmentBadge department={project.department} /></dd></div>
					<div><dt class="text-muted-foreground text-xs">Status</dt><dd class="font-semibold">{DEV_STATUS[project.dev_status]}</dd></div>
				</dl>
			</article>
		{/if}
	</div>
</section>

<div class="wrap space-y-14 py-12">
	<section aria-labelledby="weekly" class="grid gap-x-10 gap-y-6 lg:grid-cols-[minmax(0,1fr)_17rem]">
		<div>
			<div class="mb-4 flex items-baseline justify-between gap-4">
				<h2 id="weekly">Leading this week</h2>
				<a href="/leaderboard" class="link text-sm">Full leaderboard</a>
			</div>
			{#if home.weekly.length}
				<ol class="panel divide-y overflow-hidden">{#each home.weekly as entry (entry.project.id)}<LeaderboardItem {entry} />{/each}</ol>
			{:else}
				<EmptyState title="No votes yet this week" text="A new week starts every Monday. Your vote could put a project in first place."><Button href="/discover" variant="outline">Find a project to vote for</Button></EmptyState>
			{/if}
		</div>
		<section aria-labelledby="numbers">
			<h2 id="numbers" class="mb-4">UBuild so far</h2>
			<dl class="title-block grid-cols-2 lg:grid-cols-1">
				{#each stats as [value, label] (label)}
					<div class="flex flex-col-reverse lg:flex-row-reverse lg:items-baseline lg:justify-end lg:gap-2.5"><dt class="text-muted-foreground text-sm">{label}</dt><dd class="num text-2xl font-bold">{count(value)}</dd></div>
				{/each}
			</dl>
		</section>
	</section>

	<section aria-labelledby="new">
		<div class="mb-4 flex items-baseline justify-between gap-4">
			<h2 id="new">New projects</h2>
			<a href="/discover" class="link text-sm">See all projects</a>
		</div>
		{#if home.recent.length}<ProjectGrid projects={home.recent} />
		{:else}<EmptyState title="Nothing published yet" text="Be the first to show what you are building."><Button href="/submit">Submit a project</Button></EmptyState>{/if}
	</section>

	<section aria-labelledby="departments">
		<h2 id="departments" class="mb-4">Browse by department</h2>
		<DepartmentList departments={home.departments} />
	</section>
</div>
