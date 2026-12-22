<script lang="ts">
	import BadgeCheck from '@lucide/svelte/icons/badge-check';
	import Avatar from '#lib/components/Avatar.svelte';
	import DepartmentBadge from '#lib/components/DepartmentBadge.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import Rank from '#lib/components/Rank.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { AFFILIATION, date, plural, week } from '#lib/format.ts';

	let { data } = $props();
	const profile = $derived(data.profile);
	const mine = $derived(data.me?.person.id === profile.id);
	const links = $derived(
		([
			['GitHub', profile.github_url],
			['LinkedIn', profile.linkedin_url],
			['Portfolio', profile.portfolio_url]
		] as const).filter(([, url]) => url)
	);
</script>

<svelte:head>
	<title>{profile.name} | UBuild</title>
	{#if !profile.is_public}<meta name="robots" content="noindex" />{/if}
</svelte:head>

<div class="wrap space-y-10 py-8">
	<header class="panel p-6 sm:p-8 flex flex-col gap-5 sm:flex-row sm:items-start">
		<Avatar person={profile} class="size-24 text-2xl" />
		<div class="min-w-0 flex-1">
			<h1 class="flex items-center gap-2">{profile.name}{#if profile.verified}<BadgeCheck class="text-primary size-6" aria-hidden="true" /><span class="sr-only">Verified</span>{/if}</h1>
			<p class="text-muted-foreground mt-1 flex flex-wrap items-center gap-2"><DepartmentBadge department={profile.department} full />{AFFILIATION[profile.affiliation]}, joined {date(profile.joined_at)}</p>
			{#if profile.bio}<p class="mt-3 max-w-2xl whitespace-pre-line">{profile.bio}</p>{/if}
			{#if links.length}<p class="mt-3 flex gap-4">{#each links as [label, url] (label)}<a class="link" href={url} rel="noopener nofollow ugc" target="_blank">{label}</a>{/each}</p>{/if}
		</div>
		{#if mine}<Button variant="outline" href="/settings">Edit profile</Button>{/if}
	</header>

	{#if !profile.is_public}
		<EmptyState title="This profile is private" text={mine ? 'Only your name, department and picture are shown. Change this in your settings.' : `${profile.name} chose to keep their profile private.`} />
	{:else}
		{#if profile.achievements.length}
			<section aria-labelledby="achievements">
				<h2 id="achievements" class="mb-4">Weekly top three</h2>
				<ul class="panel divide-y">
					{#each profile.achievements as item (item.week_start + item.title)}
						<li class="flex items-center gap-4 px-4 py-2.5"><Rank rank={item.rank} /><span class="min-w-0 flex-1">{#if item.slug}<a class="font-semibold hover:underline" href="/projects/{item.slug}">{item.title}</a>{:else}{item.title}{/if}<span class="text-muted-foreground num block text-sm">{week(item.week_start)}, {plural(item.votes, 'vote')}</span></span></li>
					{/each}
				</ul>
			</section>
		{/if}
		<section aria-labelledby="projects">
			<h2 id="projects" class="mb-4">Projects</h2>
			{#if profile.owned.length}<ProjectGrid projects={profile.owned} />{:else}<EmptyState title="No published projects yet" />{/if}
		</section>
		{#if profile.collaborations.length}
			<section aria-labelledby="collaborations"><h2 id="collaborations" class="mb-4">Collaborations</h2><ProjectGrid projects={profile.collaborations} /></section>
		{/if}
	{/if}
</div>
