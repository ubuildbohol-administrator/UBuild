<script lang="ts">
	import { page } from '$app/state';
	import BlockU from '#lib/components/BlockU.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import LeaderboardItem from '#lib/components/LeaderboardItem.svelte';
	import ProjectCard from '#lib/components/ProjectCard.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { count } from '#lib/format.ts';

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
	<link rel="canonical" href="{page.url.origin}/" />
	<meta property="og:title" content="UBuild | Student projects at the University of Bohol" />
	<meta property="og:description" content="Explore innovations, engineering projects, and creative works built by the University of Bohol community." />
	<meta property="og:url" content="{page.url.origin}/" />
	<meta property="og:type" content="website" />
</svelte:head>

<section class="wrap grid items-center gap-x-12 gap-y-10 pt-8 pb-14 lg:grid-cols-2 lg:pt-12 lg:pb-20">
	<div>
		<h1 class="max-w-xl text-4xl font-extrabold sm:text-5xl lg:text-6xl lg:leading-[1.05]">Discover what UB students are building.</h1>
		<p class="text-muted-foreground mt-5 max-w-lg text-lg">Explore innovations, engineering projects, and creative works built by the University of Bohol community.</p>
		<div class="mt-8 flex flex-wrap gap-2 sm:gap-3">
			<Button href="/discover" size="lg">Explore Projects</Button>
			<Button href="/submit" size="lg" variant="ghost" class="bg-card">Submit a Project</Button>
		</div>
	</div>
	<BlockU departments={home.departments} projects={home.stats.projects} leader={home.weekly[0]} />
</section>

<div class="wrap space-y-16">
	<div class="grid items-start gap-x-6 gap-y-12 lg:grid-cols-[minmax(0,1fr)_21rem]">
		<section aria-labelledby="weekly">
			<div class="mb-4 flex items-baseline justify-between gap-4">
				<h2 id="weekly">Leading this week</h2>
				<a href="/leaderboard" class="link text-sm">Full leaderboard</a>
			</div>
			{#if home.weekly.length}
				<ol class="panel divide-y overflow-hidden">{#each home.weekly as entry (entry.project.id)}<LeaderboardItem {entry} />{/each}</ol>
			{:else}
				<EmptyState title="No votes yet this week" text="A new week starts every Monday. Your vote could put a project in first place."><Button href="/discover" variant="outline">Find a project to vote for</Button></EmptyState>
			{/if}
		</section>
		<div class="grid gap-6 sm:grid-cols-2 lg:grid-cols-1">
			{#if home.featured}
				<section aria-labelledby="featured">
					<div class="mb-4 flex items-baseline justify-between gap-4"><h2 id="featured">In the Spotlight</h2><a href="/spotlight" class="link text-sm">See the billboard</a></div>
					<!-- The card fills its parent, so it needs one of its own below the heading. -->
					<div><ProjectCard project={home.featured} /></div>
				</section>
			{/if}
			<section aria-labelledby="numbers">
				<h2 id="numbers" class="mb-4">Our community</h2>
				<dl class="panel space-y-3 p-5">
					{#each stats as [value, label] (label)}<div class="flex items-baseline justify-between gap-4"><dt class="text-muted-foreground">{label}</dt><dd class="num text-xl font-bold">{count(value)}</dd></div>{/each}
				</dl>
			</section>
		</div>
	</div>

	<section aria-labelledby="new">
		<div class="mb-4 flex items-baseline justify-between gap-4">
			<h2 id="new">New projects</h2>
			<a href="/discover" class="link text-sm">See all projects</a>
		</div>
		{#if home.recent.length}<ProjectGrid projects={home.recent} />
		{:else}<EmptyState title="Nothing published yet" text="Be the first to show what you are building."><Button href="/submit">Submit a project</Button></EmptyState>{/if}
	</section>
</div>
