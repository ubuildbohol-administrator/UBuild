<script lang="ts">
	import CircleAlert from '@lucide/svelte/icons/circle-alert';
	import CircleCheck from '@lucide/svelte/icons/circle-check';
	import Clock from '@lucide/svelte/icons/clock';
	import type { Snippet } from 'svelte';

	/** A short message with an icon that tells what kind it is. */
	let { tone, role, class: className = '', children }: { tone: 'success' | 'warning' | 'error'; role?: 'alert'; class?: string; children: Snippet } = $props();
	const LOOK = { success: { Icon: CircleCheck, color: 'var(--success)' }, warning: { Icon: Clock, color: 'var(--warning)' }, error: { Icon: CircleAlert, color: 'var(--destructive)' } };
	const look = $derived(LOOK[tone]);
</script>

<div {role} class="flex items-start gap-3 rounded-2xl px-4 py-3 text-sm {className}" style:background="color-mix(in oklab, {look.color} 9%, var(--card))">
	<look.Icon class="mt-px size-5 shrink-0" style="color: {look.color}" aria-hidden="true" />
	<div class="min-w-0 flex-1">{@render children()}</div>
</div>
