<script lang="ts">
	import BadgeCheck from '@lucide/svelte/icons/badge-check';
	import { AFFILIATION } from '#lib/format.ts';
	import type { Person } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';

	let { person, role }: { person: Person; role?: string } = $props();
</script>

<div class="flex items-center gap-3">
	<Avatar {person} class="size-10 text-sm" />
	<div class="min-w-0 flex-1">
		<p class="flex items-center gap-1">
			<a href="/u/{person.handle}" class="truncate font-semibold hover:underline">{person.name}</a>
			{#if person.verified}<BadgeCheck class="text-primary size-4 shrink-0" aria-hidden="true" /><span class="sr-only">Verified</span>{/if}
		</p>
		<p class="text-muted-foreground truncate text-sm">{role ?? AFFILIATION[person.affiliation]}</p>
	</div>
	<DepartmentBadge department={person.department} />
</div>
