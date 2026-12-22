<script lang="ts">
	import { PUBLIC_API_URL } from '$app/env/public';
	import type { Person } from '#lib/types.ts';

	let { person, class: className = 'size-8 text-xs' }: { person: Person; class?: string } = $props();
	const initials = $derived(
		person.name
			.split(' ')
			.filter(Boolean)
			.map((part) => part[0])
			.filter((_, i, all) => i === 0 || i === all.length - 1)
			.join('')
			.toUpperCase()
	);
</script>

{#if person.avatar}
	<img src="{PUBLIC_API_URL}/v1/media/avatars/{person.id}?v={person.avatar}" alt="" width="96" height="96" loading="lazy" class="shrink-0 rounded-full object-cover {className}" />
{:else}
	<span class="bg-muted text-muted-foreground inline-flex shrink-0 items-center justify-center rounded-full font-semibold select-none {className}" aria-hidden="true">{initials}</span>
{/if}
