<script lang="ts">
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import { plural } from '#lib/format.ts';
	import type { DepartmentCount } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';

	let { departments }: { departments: DepartmentCount[] } = $props();
</script>

<ul class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
	{#each departments as department (department.id)}
		<li>
			<a href="/discover?department={department.slug}" class="panel group hover:border-input flex h-full items-center gap-3 border-l-[3px] px-4 py-3" style:border-left-color={department.color}>
				<DepartmentIcon name={department.icon} class="size-5 shrink-0 opacity-75" />
				<span class="min-w-0 flex-1"><span class="block font-semibold group-hover:underline">{department.name}</span><span class="text-muted-foreground num text-sm">{department.abbr}, {plural(department.projects, 'project')}</span></span>
				<ArrowRight class="text-muted-foreground size-4 shrink-0" aria-hidden="true" />
			</a>
		</li>
	{/each}
</ul>
