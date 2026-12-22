<script lang="ts">
	import ChevronUp from '@lucide/svelte/icons/chevron-up';
	import Star from '@lucide/svelte/icons/star';
	import { count, plural } from '#lib/format.ts';
	import type { ProjectCard } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import ProjectImage from './ProjectImage.svelte';

	let { project, level = 'h3', priority = false }: { project: ProjectCard; level?: 'h2' | 'h3'; priority?: boolean } = $props();
</script>

<article class="panel group hover:border-input relative flex h-full flex-col overflow-hidden transition-colors">
	<div class="bg-muted aspect-video overflow-hidden border-b">
		{#if project.cover}
			<ProjectImage
				image={project.cover}
				alt=""
				{priority}
				sizes="(min-width: 1024px) 380px, (min-width: 640px) 50vw, 100vw"
				class="size-full object-cover transition-transform duration-300 group-hover:scale-[1.02]"
			/>
		{:else}
			<div class="drafting text-dept flex size-full items-center justify-center" style:--dept={project.department.color}>
				<DepartmentIcon name={project.department.icon} class="size-12 opacity-60" />
			</div>
		{/if}
	</div>
	<div class="flex flex-1 flex-col gap-2 p-4">
		<div class="flex items-center gap-2 text-xs">
			<DepartmentBadge department={project.department} />
			<span class="text-muted-foreground truncate">{project.category.name}</span>
		</div>
		<svelte:element this={level} class="text-base font-semibold">
			<!-- The link covers the card, so the whole card is one target with one name. -->
			<a href="/projects/{project.slug}" class="after:absolute after:inset-0 group-hover:underline">{project.title}</a>
		</svelte:element>
		<p class="text-muted-foreground line-clamp-2 text-sm">{project.short_description}</p>
		<div class="mt-auto flex items-center gap-3 pt-2 text-sm">
			<span class="flex min-w-0 flex-1 items-center gap-2">
				<Avatar person={project.creator} class="size-6 text-[0.625rem]" />
				<span class="truncate">{project.creator.name}{#if project.team_size > 1}<span class="text-muted-foreground ml-1">+{project.team_size - 1}<span class="sr-only"> more</span></span>{/if}</span>
			</span>
			{#if project.rating}
				<span class="num inline-flex items-center gap-1" title="{project.rating.toFixed(1)} from {plural(project.review_count, 'review')}">
					<Star class="fill-gold text-gold size-3.5" aria-hidden="true" /><span class="sr-only">Rated</span>{project.rating.toFixed(1)}
				</span>
			{/if}
			<span class="num inline-flex items-center gap-0.5 font-semibold">
				<ChevronUp class="text-primary size-4" aria-hidden="true" />{count(project.votes)}<span class="sr-only">{project.votes === 1 ? 'vote' : 'votes'}</span>
			</span>
		</div>
	</div>
</article>
