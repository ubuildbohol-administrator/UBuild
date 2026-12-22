<script lang="ts">
	import Search from '@lucide/svelte/icons/search';
	import Users from '@lucide/svelte/icons/users-round';
	import { goto } from '$app/navigation';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import ProfileCard from '#lib/components/ProfileCard.svelte';
	import { plural } from '#lib/format.ts';

	let { data } = $props();
	let timer: ReturnType<typeof setTimeout>;
	function type(event: Event & { currentTarget: HTMLInputElement }) {
		const q = event.currentTarget.value.trim();
		clearTimeout(timer);
		timer = setTimeout(() => goto(q ? `/people?q=${encodeURIComponent(q)}` : '/people', { reset: false, replace: true }), 250);
	}
</script>

<svelte:head>
	<title>People | UBuild</title>
	<meta name="description" content="Find verified University of Bohol students and alumni and see what they have built." />
	{#if data.q}<meta name="robots" content="noindex" />{/if}
</svelte:head>
<div class="wrap space-y-6 py-8 sm:py-10">
	<div><h1>People</h1><p class="text-muted-foreground mt-2 text-lg">Find the students and alumni behind the projects.</p></div>
	<form role="search" class="relative max-w-xl" onsubmit={() => clearTimeout(timer)}>
		<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-4 size-5 -translate-y-1/2" aria-hidden="true" />
		<input type="search" name="q" value={data.q} oninput={type} maxlength="60" autocomplete="off" aria-label="Search people" placeholder="Search by name or username" class="field-input field-soft !min-h-12 !pl-12" />
	</form>
	{#if data.people.length}
		<p class="text-muted-foreground num text-sm" role="status">{plural(data.paging.total, 'person', 'people')}</p>
		<ul class="grid gap-4 lg:grid-cols-2">{#each data.people as person (person.id)}<li class="sharpen min-w-0"><ProfileCard {person} link /></li>{/each}</ul>
		<Pagination meta={data.paging} />
	{:else if data.q.length > 1}
		<EmptyState icon={Search} title="No one found" text="Check the spelling. People who are not verified yet, or who keep their profile private, do not appear here." />
	{:else}
		<EmptyState icon={Users} title="Who are you looking for?" text="Type at least two letters of a name or username." />
	{/if}
</div>
