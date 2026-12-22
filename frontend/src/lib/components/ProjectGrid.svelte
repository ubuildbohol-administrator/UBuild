<script lang="ts">
	import type { ProjectCard as Card } from '#lib/types.ts';
	import ProjectCard from './ProjectCard.svelte';

	let { projects, level = 'h3', priority = false }: { projects: Card[]; level?: 'h2' | 'h3'; priority?: boolean } = $props();
</script>

<ul class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
	{#each projects as project, i (project.id)}<li class="sharpen min-w-0"><ProjectCard {project} {level} priority={priority && i === 0} /></li>{/each}
</ul>
