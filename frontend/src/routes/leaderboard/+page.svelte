<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Countdown from '#lib/components/Countdown.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import LeaderboardItem from '#lib/components/LeaderboardItem.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { date, DEV_STATUS } from '#lib/format.ts';

	let { data } = $props();
	const PERIODS = [
		['week', 'This week'],
		['month', 'This month'],
		['all', 'All time'],
		['rated', 'Top rated']
	];
	const get = (key: string) => page.url.searchParams.get(key) ?? '';
	const withParam = (key: string, value: string) => {
		const search = new URLSearchParams(page.url.search);
		search.delete('page');
		if (value) search.set(key, value);
		else search.delete(key);
		return `/leaderboard${search.size ? `?${search}` : ''}`;
	};
	const selects = $derived([
		{ name: 'department', label: 'Department', all: 'All departments', options: data.filters.departments.map((d) => [d.slug, d.name]) },
		{ name: 'category', label: 'Category', all: 'All categories', options: data.filters.categories.map((c) => [c.slug, c.name]) },
		{ name: 'status', label: 'Status', all: 'Any status', options: Object.entries(DEV_STATUS) }
	]);
	const perPage = 25;
	const rated = $derived(data.board.period === 'rated');
</script>

<svelte:head>
	<title>Leaderboard | UBuild</title>
	<meta name="description" content="The University of Bohol student projects with the most votes this week, this month and of all time, and the best rated ones." />
</svelte:head>

<div class="wrap space-y-6 py-8">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1>Leaderboard</h1>
			<p class="text-muted-foreground mt-1">
				{#if data.board.starts_at}Votes since {date(data.board.starts_at)}, Philippine time.{:else if rated}The best stars of all time. Many good ratings count for more than one perfect score.{:else}Every vote since UBuild opened.{/if}
				<a class="link" href="/rules">{rated ? 'How ratings work' : 'How voting works'}</a>
			</p>
		</div>
		{#if data.board.ends_at}<Countdown until={data.board.ends_at} label={data.board.period === 'month' ? 'Month ends in' : 'Week ends in'} />{/if}
	</div>

	<div class="flex flex-wrap items-center gap-3">
		<nav class="bg-card shadow-lift flex w-full rounded-full p-1 sm:w-auto" aria-label="Ranking">
			{#each PERIODS as [value, label] (value)}
				<a href={withParam('period', value === 'week' ? '' : value!)} aria-current={data.board.period === value ? 'page' : undefined} class="aria-[current]:bg-primary aria-[current]:text-primary-foreground flex h-9 flex-1 items-center justify-center rounded-full px-2 text-sm font-semibold whitespace-nowrap sm:px-4 transition-colors">{label}</a>
			{/each}
		</nav>
		<form class="grid basis-full gap-2 sm:grid-cols-3 lg:flex-1 lg:basis-0" action="/leaderboard">
			<input type="hidden" name="period" value={get('period')} />
			{#each selects as select (select.name)}
				<select name={select.name} aria-label={select.label} class="field-input field-soft" value={get(select.name)} onchange={(e) => goto(withParam(select.name, e.currentTarget.value), { reset: false })}>
					<option value="">{select.all}</option>
					{#each select.options as [value, label] (value)}<option {value}>{label}</option>{/each}
				</select>
			{/each}
			<noscript><button class="field-input">Apply</button></noscript>
		</form>
	</div>

	{#if data.board.entries.length}
		<ol class="panel divide-y overflow-hidden" start={data.board.entries[0]?.rank}>{#each data.board.entries as entry (entry.project.id)}<LeaderboardItem {entry} {rated} />{/each}</ol>
		<Pagination meta={{ page: data.page, per_page: perPage, total: data.board.total }} />
	{:else if rated}
		<EmptyState title="No ratings here yet" text="Projects appear as soon as someone gives them stars."><Button variant="outline" href="/discover">Find a project to rate</Button></EmptyState>
	{:else}
		<EmptyState title="No votes here yet" text="Projects appear as soon as they get their first vote in this period."><Button variant="outline" href="/discover">Find a project to vote for</Button></EmptyState>
	{/if}
	<p><a class="link" href="/leaderboard/archive">See past weekly winners</a></p>
</div>
