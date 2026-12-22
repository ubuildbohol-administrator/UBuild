<script lang="ts">
	import DepartmentBadge from '#lib/components/DepartmentBadge.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { plural, week } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Past winners | UBuild</title><meta name="description" content="The winning University of Bohol student project of every past week." /></svelte:head>
<div class="wrap space-y-6 py-8">
	<div><h1>Past winners</h1><p class="text-muted-foreground mt-1">Results are fixed when the week closes on Monday at midnight, Philippine time.</p></div>
	{#if data.weeks.length}
		<ul class="panel divide-y overflow-hidden">
			{#each data.weeks as item (item.week_start)}
				<li class="hover:bg-muted/50 relative flex flex-wrap items-center gap-x-6 gap-y-1 px-4 py-3.5">
					<a href="/leaderboard/archive/{item.week_start}" class="num w-56 font-semibold after:absolute after:inset-0">{week(item.week_start)}</a>
					{#if item.winner}
						<span class="flex min-w-0 flex-1 items-center gap-2">{#if item.winner.department}<DepartmentBadge department={item.winner.department} />{/if}<span class="truncate">{item.winner.title}</span></span>
						<span class="text-muted-foreground num text-sm">{plural(item.winner.votes, 'vote')}, {plural(item.projects, 'project')} ranked</span>
					{:else}<span class="text-muted-foreground flex-1">No votes this week</span>{/if}
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No finished weeks yet" text="The first result appears after the current week closes." />{/if}
</div>
