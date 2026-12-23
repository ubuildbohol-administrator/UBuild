<script lang="ts">
	import Star from '@lucide/svelte/icons/star';
	import { count, plural } from '#lib/format.ts';
	import type { RankedProject } from '#lib/types.ts';
	import Collab from './Collab.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import PersonName from './PersonName.svelte';
	import ProjectTile from './ProjectTile.svelte';
	import Rank from './Rank.svelte';

	let { entry, rated = false }: { entry: RankedProject; rated?: boolean } = $props();
	const project = $derived(entry.project);
</script>

<li class="sharpen group hover:bg-muted/50 relative flex items-center gap-3 px-3 py-4 transition-colors sm:gap-4 sm:px-5">
	<Rank rank={entry.rank} />
	<ProjectTile {project} class="size-12 sm:size-14" />
	<div class="min-w-0 flex-1">
		<a href="/projects/{project.slug}" class="block truncate text-base font-semibold after:absolute after:inset-0 group-hover:underline">{project.title}</a>
		<p class="text-muted-foreground truncate text-sm">{project.short_description}</p>
		<div class="text-muted-foreground relative z-10 mt-1 flex w-fit max-w-full items-center gap-2 text-sm">
			<DepartmentBadge department={project.department} />
			<PersonName person={project.creator} />
			<Collab team={project.team} title={project.title} class="text-foreground" />
		</div>
	</div>
	<p class="num shrink-0 text-right leading-tight">
		{#if rated}
			<strong class="flex items-center justify-end gap-1 text-lg"><Star class="fill-gold text-gold size-4.5" aria-hidden="true" /><span class="sr-only">Rated</span>{project.rating?.toFixed(1)}</strong>
			<span class="text-muted-foreground text-xs">{plural(project.review_count, 'rating')}</span>
		{:else}
		<strong class="block text-lg">{count(entry.period_votes)}</strong>
		<span class="text-muted-foreground text-xs">{entry.period_votes === 1 ? 'vote' : 'votes'}{#if project.votes !== entry.period_votes}<br />{count(project.votes)} in total{/if}</span>
		{/if}
	</p>
</li>
