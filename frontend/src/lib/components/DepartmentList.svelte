<script lang="ts">
	import { plural } from '#lib/format.ts';
	import type { DepartmentCount } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';

	let { departments }: { departments: DepartmentCount[] } = $props();
</script>

<ul class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
	{#each departments as department (department.id)}
		<li>
			<a href="/discover?department={department.slug}" class="panel group flex h-full items-center gap-4 p-4" style:--dept={department.color}>
				<span class="tint flex size-14 shrink-0 items-center justify-center rounded-lg"><DepartmentIcon name={department.icon} class="size-6" /></span>
				<span class="min-w-0 flex-1"><span class="block font-semibold group-hover:underline">{department.name}</span><span class="text-muted-foreground num text-sm">{department.abbr}, {plural(department.projects, 'project')}</span></span>
			</a>
		</li>
	{/each}
</ul>
