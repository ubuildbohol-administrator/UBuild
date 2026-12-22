<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import MyProjectRow from '#lib/components/MyProjectRow.svelte';
	import NotificationItem from '#lib/components/NotificationItem.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import YouMenu from '#lib/components/YouMenu.svelte';
	import { count } from '#lib/format.ts';

	let { data } = $props();
	const live = $derived(data.projects.filter((p) => p.state === 'published'));
	const sum = (key: 'views' | 'votes' | 'week_votes' | 'comments') => live.reduce((n, p) => n + p.stats[key], 0);
	const stats = $derived([
		['Published', live.length],
		['Views', sum('views')],
		['Votes', sum('votes')],
		['Votes this week', sum('week_votes')],
		['Comments', sum('comments')]
	] as const);
</script>

<svelte:head><title>Dashboard | UBuild</title></svelte:head>
<div class="lg:hidden"><h1 class="sr-only">You</h1><YouMenu me={data.me} projects={data.projects.length} /></div>
<div class="space-y-8 max-lg:hidden">
	<div class="flex flex-wrap items-center justify-between gap-3"><h1>Hello, {data.me.person.name.split(' ')[0]}</h1>{#if data.projects.length}<Button href="/submit">Submit a project</Button>{/if}</div>
	{#if live.length}
		<dl class="blocks grid-cols-2 sm:grid-cols-5">
			{#each stats as [label, value] (label)}<div class="last:col-span-2 sm:last:col-span-1"><dt class="text-muted-foreground text-sm">{label}</dt><dd class="num text-2xl font-bold">{count(value)}</dd></div>{/each}
		</dl>
	{/if}
	<section aria-labelledby="recent">
		<div class="mb-3 flex items-baseline justify-between"><h2 id="recent">Your projects</h2><a class="link text-sm" href="/dashboard/projects">See all</a></div>
		{#if data.projects.length}<ul class="panel divide-y">{#each data.projects.slice(0, 5) as project (project.id)}<MyProjectRow {project} />{/each}</ul>
		{:else}<EmptyState title="No projects yet" text="Start a draft now. Nobody sees it until it is approved."><Button href="/submit">Start a draft</Button></EmptyState>{/if}
	</section>
	{#if data.notifications.length}
		<section aria-labelledby="news">
			<div class="mb-3 flex items-baseline justify-between"><h2 id="news">Latest notifications</h2><a class="link text-sm" href="/dashboard/notifications">See all</a></div>
			<div class="panel divide-y">{#each data.notifications as item (item.id)}<NotificationItem {item} />{/each}</div>
		</section>
	{/if}
</div>
