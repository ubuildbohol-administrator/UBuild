<script lang="ts">
	import ChevronUp from '@lucide/svelte/icons/chevron-up';
	import Star from '@lucide/svelte/icons/star';
	import { count, plural } from '#lib/format.ts';
	import type { ProjectCard } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import PersonName from './PersonName.svelte';
	import ProjectImage from './ProjectImage.svelte';
	import ProjectTile from './ProjectTile.svelte';

	let { project, level = 'h3', priority = false }: { project: ProjectCard; level?: 'h2' | 'h3'; priority?: boolean } = $props();
</script>

<article class="panel group relative flex h-full flex-col p-2">
	<div class="bg-muted aspect-video overflow-hidden rounded-lg">
		{#if project.cover}
			<ProjectImage
				image={project.cover}
				alt=""
				{priority}
				sizes="(min-width: 1024px) 380px, (min-width: 640px) 50vw, 100vw"
				class="size-full object-cover transition-transform duration-500 group-hover:scale-[1.02]"
			/>
		{:else}
			<div class="tint flex size-full items-center justify-center" style:--dept={project.department.color}>
				<DepartmentIcon name={project.department.icon} class="size-12" />
			</div>
		{/if}
	</div>
	<div class="flex flex-1 flex-col gap-2 p-3 pt-4">
		<div class="flex items-center gap-3">
			{#if project.logo}<ProjectTile {project} class="size-12" />{/if}
			<div class="min-w-0 flex-1">
				<svelte:element this={level} class="text-lg leading-snug font-semibold">
					<!-- The link covers the card, so all of it opens the project. Only the creator's name sits above it. -->
					<a href="/projects/{project.slug}" class="after:absolute after:inset-0 group-hover:underline">{project.title}</a>
				</svelte:element>
				<p class="text-muted-foreground truncate text-sm">{project.category.name}</p>
			</div>
		</div>
		<p class="text-muted-foreground line-clamp-2 text-sm">{project.short_description}</p>
		<div class="mt-auto flex items-center gap-3 pt-2 text-sm">
			<span class="flex min-w-0 flex-1 items-center gap-2">
				<Avatar person={project.creator} class="size-7 text-[0.625rem]" />
				<PersonName person={project.creator} class="relative z-10" />{#if project.team_size > 1}<span class="text-muted-foreground">+{project.team_size - 1}<span class="sr-only"> more</span></span>{/if}
			</span>
			<DepartmentBadge department={project.department} />
			{#if project.rating}
				<span class="num inline-flex items-center gap-1" title="{project.rating.toFixed(1)} from {plural(project.review_count, 'rating')}">
					<Star class="fill-gold text-gold size-3.5" aria-hidden="true" /><span class="sr-only">Rated</span>{project.rating.toFixed(1)}<span class="text-muted-foreground"><span aria-hidden="true">({count(project.review_count)})</span><span class="sr-only">from {plural(project.review_count, 'rating')}</span></span>
				</span>
			{:else}
				<span class="text-muted-foreground inline-flex items-center gap-1" title="No ratings yet"><Star class="size-3.5" aria-hidden="true" /><span aria-hidden="true">0</span><span class="sr-only">No ratings yet</span></span>
			{/if}
			<span class="num inline-flex items-center gap-0.5 font-semibold">
				<ChevronUp class="text-primary size-4" aria-hidden="true" />{count(project.votes)}<span class="sr-only">{project.votes === 1 ? 'vote' : 'votes'}</span>
			</span>
		</div>
	</div>
</article>
