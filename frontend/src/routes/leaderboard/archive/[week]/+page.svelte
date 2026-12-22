<script lang="ts">
	import DepartmentBadge from '#lib/components/DepartmentBadge.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Rank from '#lib/components/Rank.svelte';
	import { count, week } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Winners, {week(data.results.week_start)} | UBuild</title></svelte:head>
<div class="wrap space-y-6 py-8">
	<div><a class="link text-sm" href="/leaderboard/archive">All past winners</a><h1 class="mt-1">{week(data.results.week_start)}</h1></div>
	{#if data.results.results.length}
		<ol class="panel divide-y overflow-hidden">
			{#each data.results.results as entry (entry.rank)}
				<li class="flex items-center gap-4 px-4 py-3">
					<Rank rank={entry.rank} />
					<div class="min-w-0 flex-1">
						{#if entry.slug}<a class="font-semibold hover:underline" href="/projects/{entry.slug}">{entry.title}</a>{:else}<span class="font-semibold">{entry.title}</span>{/if}
						<p class="text-muted-foreground flex items-center gap-2 text-sm">{#if entry.department}<DepartmentBadge department={entry.department} />{/if}<span class="truncate">{entry.creator_name}{entry.category ? `, ${entry.category.name}` : ''}</span></p>
					</div>
					<p class="num text-right"><strong class="block text-lg">{count(entry.votes)}</strong><span class="text-muted-foreground text-xs">{count(entry.total_votes)} in total then</span></p>
				</li>
			{/each}
		</ol>
	{:else}<EmptyState title="No votes this week" />{/if}
</div>
