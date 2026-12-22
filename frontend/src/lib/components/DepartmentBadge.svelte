<script lang="ts">
	import type { Department } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';

	let { department, full = false }: { department: Department; full?: boolean } = $props();
</script>

<!-- A drafting tag: coloured edge, icon and code. The text itself stays high-contrast for any department colour. -->
<span
	class="bg-card inline-flex max-w-full items-center gap-1.5 rounded-sm border border-l-[3px] py-0.5 pr-2 pl-1.5 text-xs font-semibold"
	style:border-left-color={department.color}
	title={department.name}
>
	<DepartmentIcon name={department.icon} class="size-3.5 shrink-0 opacity-75" />
	{#if full}<span class="truncate">{department.name}</span>{:else}<span aria-hidden="true">{department.abbr}</span><span class="sr-only">{department.name}</span>{/if}
</span>
