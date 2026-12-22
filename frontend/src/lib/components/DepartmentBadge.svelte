<script lang="ts">
	import type { Department } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';

	let { department, full = false }: { department: Department; full?: boolean } = $props();
</script>

<!-- Only the icon carries the colour. The text itself stays high-contrast for any department colour. -->
<span
	class="bg-muted text-foreground inline-flex max-w-full items-center gap-1.5 rounded-full py-0.5 pr-2.5 pl-2 text-xs font-semibold"
	style:--dept={department.color}
	title={department.name}
>
	<DepartmentIcon name={department.icon} class="text-dept size-3.5 shrink-0" />
	{#if full}<span class="truncate">{department.name}</span>{:else}<span aria-hidden="true">{department.abbr}</span><span class="sr-only">{department.name}</span>{/if}
</span>
