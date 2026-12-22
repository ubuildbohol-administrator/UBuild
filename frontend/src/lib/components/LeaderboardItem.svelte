<script lang="ts">
	import { count } from '#lib/format.ts';
	import type { RankedProject } from '#lib/types.ts';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import ProjectImage from './ProjectImage.svelte';
	import Rank from './Rank.svelte';

	let { entry }: { entry: RankedProject } = $props();
	const project = $derived(entry.project);
</script>

<li class="group hover:bg-muted/50 relative flex items-center gap-3 px-3 py-3 transition-colors sm:gap-4 sm:px-4">
	<Rank rank={entry.rank} />
	<div class="bg-muted text-muted-foreground hidden h-12 w-20 shrink-0 items-center justify-center overflow-hidden rounded-sm sm:flex">
		{#if project.cover}<ProjectImage image={project.cover} alt="" variant="thumb" class="size-full object-cover" />
		{:else}<DepartmentIcon name={project.department.icon} class="size-5" />{/if}
	</div>
	<div class="min-w-0 flex-1">
		<a href="/projects/{project.slug}" class="block truncate font-semibold after:absolute after:inset-0 group-hover:underline">{project.title}</a>
		<p class="text-muted-foreground flex items-center gap-2 text-sm">
			<DepartmentBadge department={project.department} />
			<span class="truncate">{project.creator.name}<span class="hidden md:inline">, {project.category.name}</span></span>
		</p>
	</div>
	<p class="num shrink-0 text-right leading-tight">
		<strong class="block text-lg">{count(entry.period_votes)}</strong>
		<span class="text-muted-foreground text-xs">{entry.period_votes === 1 ? 'vote' : 'votes'}{#if project.votes !== entry.period_votes}<br />{count(project.votes)} in total{/if}</span>
	</p>
</li>
