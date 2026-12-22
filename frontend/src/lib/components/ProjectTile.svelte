<script lang="ts">
	import type { ProjectCard } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import ProjectImage from './ProjectImage.svelte';

	let { project, class: className }: { project: ProjectCard; class?: string } = $props();
</script>

<div class="tint shrink-0 items-center justify-center overflow-hidden rounded-lg {className}" style:--dept={project.department.color}>
	{#if project.cover}<ProjectImage image={project.cover} alt="" variant="thumb" class="size-full object-cover" />
	{:else}<DepartmentIcon name={project.department.icon} class="size-1/2" />{/if}
</div>
