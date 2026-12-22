<script lang="ts">
	import { navigating, page } from '$app/state';
	import type { Snippet } from 'svelte';

	/** Section navigation: a column on desktop, a scrolling row on phones. */
	type Props = { title: string; links: { href: string; label: string; count?: number }[]; children: Snippet };
	let { title, links, children }: Props = $props();
	// The longest matching address wins, so /admin does not light up on /admin/users.
	const path = $derived((navigating.to?.url ?? page.url).pathname);
	const active = $derived(links.filter((l) => path === l.href || path.startsWith(`${l.href}/`)).sort((a, b) => b.href.length - a.href.length)[0]);
</script>

<div class="wrap grid gap-x-10 gap-y-6 py-6 lg:grid-cols-[12rem_minmax(0,1fr)] lg:py-8">
	<nav aria-label={title} class="-mx-4 overflow-x-auto px-4 lg:sticky lg:top-20 lg:mx-0 lg:self-start lg:overflow-visible lg:px-0">
		<p class="text-muted-foreground mb-2 hidden px-4 text-sm font-semibold lg:block">{title}</p>
		<ul class="flex gap-1 lg:flex-col">
			{#each links as link (link.href)}
				<li>
					<a href={link.href} aria-current={active === link ? 'page' : undefined} class="hover:bg-muted aria-[current]:bg-card aria-[current]:text-foreground text-muted-foreground flex items-center justify-between gap-2 rounded-full px-4 py-2.5 text-sm font-semibold whitespace-nowrap">
						{link.label}{#if link.count}<span class="num bg-primary text-primary-foreground rounded-full px-2 text-xs">{link.count}</span>{/if}
					</a>
				</li>
			{/each}
		</ul>
	</nav>
	<div class="min-w-0">{@render children()}</div>
</div>
