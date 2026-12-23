<script lang="ts">
	import { AFFILIATION } from '#lib/format.ts';
	import type { Person } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import PersonName from './PersonName.svelte';

	let { person, role }: { person: Person; role?: string } = $props();
</script>

<div class="flex items-center gap-4">
	<Avatar {person} class="size-11 text-sm" />
	<div class="min-w-0 flex-1">
		<p class="flex"><PersonName {person} class="font-semibold" /></p>
		<p class="text-muted-foreground mt-0.5 truncate text-sm">{role ?? AFFILIATION[person.affiliation] ?? person.affiliation}</p>
	</div>
	<DepartmentBadge department={person.department} />
</div>
