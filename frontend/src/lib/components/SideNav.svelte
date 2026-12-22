<script lang="ts">
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import { navigating, page } from '$app/state';
	import type { Snippet } from 'svelte';
	import SlowPage from './SlowPage.svelte';

	/** Section navigation: a column on desktop. On phones a scrolling row or, with `tab`, only the way back: the You tab already lists these pages. `title` names it for screen readers. */
	type Props = { title: string; links: { href: string; label: string; icon: typeof ArrowLeft; count?: number }[]; back?: boolean; tab?: boolean; children: Snippet };
	let { title, links, back = false, tab = false, children }: Props = $props();
	// The longest matching address wins, so /admin does not light up on /admin/users.
	const path = $derived((navigating.to?.url ?? page.url).pathname);
	let nav: HTMLElement;
	const active = $derived(links.filter((l) => path === l.href || path.startsWith(`${l.href}/`)).sort((a, b) => b.href.length - a.href.length)[0]);
	// On phones the row scrolls, so bring the current page into view.
	$effect(() => {
		const at = active && nav.querySelector<HTMLElement>(`[href="${active.href}"]`);
		if (at) nav.scrollLeft = at.offsetLeft - nav.offsetLeft - 16;
	});
</script>

<div class="wrap grid gap-x-10 gap-y-6 py-6 lg:grid-cols-[13rem_minmax(0,1fr)] lg:py-8">
	{#if tab && path !== '/dashboard'}<a href="/dashboard" class="text-primary -mb-2 -ml-1.5 flex h-10 items-center gap-0.5 justify-self-start pr-3 text-base font-semibold lg:hidden"><ChevronLeft class="size-6" aria-hidden="true" />You</a>{/if}
	<div class="space-y-3 lg:sticky lg:top-22 lg:self-start {tab ? 'max-lg:hidden' : ''}">
		{#if back}<a href="/dashboard" class="bg-primary/10 text-primary hover:bg-primary/15 inline-flex h-10 items-center gap-2 rounded-full pr-5 pl-4 text-sm font-semibold transition-colors"><ArrowLeft class="size-4" aria-hidden="true" />Back to dashboard</a>{/if}
		<nav bind:this={nav} aria-label={title} class="-mx-4 overflow-x-auto px-4 py-1 lg:mx-0 lg:overflow-visible lg:p-0">
			<ul class="flex gap-1 lg:flex-col">
				{#each links as link (link.href)}
					<li>
						<a href={link.href} aria-current={active === link ? 'page' : undefined} class="group hover:bg-muted aria-[current]:bg-card aria-[current]:shadow-lift aria-[current]:text-foreground text-muted-foreground flex h-11 items-center gap-3 rounded-full px-4 text-sm font-semibold whitespace-nowrap transition-colors">
							<link.icon class="group-aria-[current]:text-primary size-4.5 shrink-0" aria-hidden="true" />{link.label}{#if link.count}<span class="num bg-primary text-primary-foreground ml-auto rounded-full px-2 text-xs">{link.count}</span>{/if}
						</a>
					</li>
				{/each}
			</ul>
		</nav>
	</div>
	<div class="relative min-w-0"><SlowPage inside>{@render children()}</SlowPage></div>
</div>
