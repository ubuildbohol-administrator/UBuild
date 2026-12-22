<script lang="ts">
	import { navigating } from '$app/state';
	import type { Snippet } from 'svelte';

	/**
	 * Outlines of the next page, shown only when it takes a moment, so quick pages never flicker.
	 * They lie over the old page instead of replacing it, which keeps its scroll position for the back button.
	 * `inside`: used next to a side navigation, which stays while its own pages load.
	 */
	let { inside = false, children }: { inside?: boolean; children: Snippet } = $props();
	let slow = $state(false);

	const section = (path = '') => /^\/(dashboard|settings|admin)(?=\/|$)/.exec(path)?.[1];
	const from = $derived(navigating.from?.url.pathname);
	const to = $derived(navigating.to?.url.pathname);
	const mine = $derived(!!to && to !== from && inside === (!!section(to) && section(to) === section(from)));
	const cards = $derived(!inside && /^\/($|discover|spotlight|blog$)/.test(to ?? ''));

	$effect(() => {
		if (!mine) return;
		const timer = setTimeout(() => (slow = true), 250);
		return () => {
			clearTimeout(timer);
			slow = false;
		};
	});
</script>

{@render children()}
{#if slow && mine}
	<!-- Wider than the column, so the old page's shadows are covered too. -->
	<div class="page bg-background absolute z-10 min-h-[75vh] {inside ? '-inset-x-4 inset-y-0 px-4' : 'inset-0'}" aria-hidden="true" data-testid="skeleton">
		<div class="sticky top-20 animate-pulse {inside ? '' : 'wrap pt-8'}">
			<div class="bar h-9 w-56 max-w-full rounded-xl"></div>
			<div class="bar mt-3 h-4 w-80 max-w-full rounded-lg"></div>
			{#if cards}
				<div class="mt-8 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
					{#each { length: 6 } as _, i (i)}
						<div class="panel p-3 {i > 1 ? 'max-sm:hidden' : ''}">
							<div class="bar aspect-video rounded-2xl"></div>
							<div class="bar mx-2 mt-4 h-4 w-2/3 rounded-lg"></div>
							<div class="bar mx-2 mt-2.5 h-3 w-5/6 rounded-lg"></div>
							<div class="mx-2 mt-5 mb-2 flex items-center gap-2"><div class="bar size-6 rounded-full"></div><div class="bar h-3 w-24 rounded-lg"></div></div>
						</div>
					{/each}
				</div>
			{:else}
				<div class="panel mt-8 divide-y">
					{#each { length: 5 } as _, i (i)}
						<div class="flex items-center gap-4 p-5"><div class="bar size-10 shrink-0 rounded-full"></div><div class="flex-1"><div class="bar h-4 w-1/3 rounded-lg"></div><div class="bar mt-2.5 h-3 w-3/4 rounded-lg"></div></div></div>
					{/each}
				</div>
			{/if}
		</div>
	</div>
{/if}

<style>
	.bar {
		background: color-mix(in oklab, var(--foreground) 9%, transparent);
	}
	.page {
		animation: appear 0.2s ease-out;
	}
	@keyframes appear {
		from {
			opacity: 0;
		}
	}
</style>
