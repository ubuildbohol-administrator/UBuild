<script lang="ts">
	import Lock from '@lucide/svelte/icons/lock';
	import Rocket from '@lucide/svelte/icons/rocket';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ProfileCard from '#lib/components/ProfileCard.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import Rank from '#lib/components/Rank.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { plural, week } from '#lib/format.ts';

	let { data } = $props();
	const profile = $derived(data.profile);
	const mine = $derived(data.me?.person.id === profile.id);
	const made = $derived([...profile.owned, ...profile.collaborations]);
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
	<ProfileCard person={{ ...profile, ...(profile.is_public && { projects: made.length, votes: made.reduce((sum, p) => sum + p.votes, 0) }) }}>
		{#if links.length}<p class="mt-4 flex gap-4">{#each links as [label, url] (label)}<a class="link" href={url} rel="noopener nofollow ugc" target="_blank">{label}</a>{/each}</p>{/if}
		{#snippet action()}{#if mine}<Button variant="outline" href="/settings">Edit profile</Button>{/if}{/snippet}
	</ProfileCard>

	{#if !profile.is_public}
		<EmptyState icon={Lock} title="This profile is private" text={mine ? 'Only your name, department and picture are shown. Change this in your settings.' : `${profile.name} chose to keep their profile private.`} />
	{:else}
		{#if profile.achievements.length}
			<section aria-labelledby="achievements">
				<h2 id="achievements" class="mb-4">Weekly top three</h2>
				<ul class="panel divide-y overflow-hidden">
					{#each profile.achievements as item (item.week_start + item.title)}
						<li class="flex items-center gap-4 px-4 py-2.5"><Rank rank={item.rank} /><span class="min-w-0 flex-1">{#if item.slug}<a class="font-semibold hover:underline" href="/projects/{item.slug}">{item.title}</a>{:else}{item.title}{/if}<span class="text-muted-foreground num block text-sm">{week(item.week_start)}, {plural(item.votes, 'vote')}</span></span></li>
					{/each}
				</ul>
			</section>
		{/if}
		<section aria-labelledby="projects">
			<h2 id="projects" class="mb-4">Projects by {profile.name}</h2>
			{#if profile.owned.length}<ProjectGrid projects={profile.owned} />{:else}<EmptyState icon={Rocket} title="No projects yet">{#if mine}<Button href="/submit">Submit a project</Button>{/if}</EmptyState>{/if}
		</section>
		{#if profile.collaborations.length}
			<section aria-labelledby="collaborations"><h2 id="collaborations" class="mb-4">Collaborations</h2><ProjectGrid projects={profile.collaborations} /></section>
		{/if}
	{/if}
</div>
