<script lang="ts">
	import { PUBLIC_API_URL } from '$app/env/public';
	import type { Person } from '#lib/types.ts';

	let { person, class: className = 'size-8 text-xs', plain = false }: { person: Person; class?: string; /** Without the hat of the season, for the ID card. */ plain?: boolean } = $props();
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

<span class={['relative inline-flex shrink-0 rounded-full select-none', !plain && 'hat', !plain && person.ceo && 'ring-gold ring-offset-card ring-2 ring-offset-2', className]}>
	{#if person.avatar}
		<img src="{PUBLIC_API_URL}/v1/media/avatars/{person.id}?v={person.avatar}" alt="" width="96" height="96" loading="lazy" class="size-full rounded-full object-cover" />
	{:else}
		<span class="bg-muted text-muted-foreground inline-flex size-full items-center justify-center rounded-full font-semibold" aria-hidden="true">{initials}</span>
	{/if}
</span>
