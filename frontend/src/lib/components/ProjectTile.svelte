<script lang="ts">
	import { PUBLIC_API_URL } from '$app/env/public';
	import type { Cover, Department } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import ProjectImage from './ProjectImage.svelte';

	/** The project as an app icon: its logo, else its cover, else its department's icon. */
	type Props = { project: { logo?: string | null; cover?: Cover | null; department: Department }; draft?: boolean; class?: string };
	let { project, draft = false, class: className = 'size-14' }: Props = $props();
</script>

<span class="app-icon tint flex shrink-0 items-center justify-center {className}" style:--dept={project.department.color}>
	{#if project.logo}<img src="{draft ? '/media' : `${PUBLIC_API_URL}/v1/media`}/logos/{project.logo}" alt="" width="400" height="400" loading="lazy" decoding="async" class="bg-card size-full object-cover" />
	{:else if project.cover}<ProjectImage image={project.cover} alt="" variant="thumb" {draft} class="size-full object-cover" />
	{:else}<DepartmentIcon name={project.department.icon} class="size-1/2" />{/if}
</span>
