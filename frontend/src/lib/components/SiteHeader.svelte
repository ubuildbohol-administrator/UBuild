<script lang="ts">
	import MenuIcon from '@lucide/svelte/icons/menu';
	import Plus from '@lucide/svelte/icons/plus';
	import Search from '@lucide/svelte/icons/search';
	import X from '@lucide/svelte/icons/x';
	import { afterNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import type { Me } from '#lib/types.ts';
	import type AccountMenus from './AccountMenus.svelte';
	import Logo from './Logo.svelte';
	import { Button } from './ui/button/index.ts';

	/** `Account` is loaded only for signed-in people; see +layout.ts. */
	let { me, Account }: { me: Me | null; Account: typeof AccountMenus | null } = $props();
	const LINKS = [
		['/', 'Home'],
		['/discover', 'Discover'],
		['/leaderboard', 'Leaderboard'],
		['/departments', 'Departments']
	] as const;
	const current = (href: string) => (href === '/' ? page.url.pathname === '/' : page.url.pathname.startsWith(href)) || undefined;

	let details = $state<HTMLDetailsElement>();
	afterNavigate(() => details?.removeAttribute('open'));
</script>

{#snippet search(id: string)}
	<form action="/discover" role="search" class="relative w-full">
		<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2" aria-hidden="true" />
		<input {id} type="search" name="q" maxlength="100" placeholder="Search projects" aria-label="Search all projects" class="field-input !min-h-9 !py-1.5 !pl-8" />
	</form>
{/snippet}

<header class="bg-card sticky top-0 z-40 border-b">
	<div class="wrap flex h-16 items-center gap-2 lg:gap-4">
		<a href="/" aria-label="UBuild, home"><Logo /></a>
		<nav class="hidden h-full items-stretch lg:flex" aria-label="Main">
			{#each LINKS as [href, label] (href)}
				<a {href} aria-current={current(href) && 'page'} class="text-muted-foreground hover:text-foreground aria-[current]:border-primary aria-[current]:text-foreground flex items-center border-b-2 border-transparent px-3 text-sm font-semibold">{label}</a>
			{/each}
		</nav>
		<div class="ml-auto hidden max-w-60 flex-1 md:block">{@render search('search')}</div>
		<div class="ml-auto flex items-center gap-1 md:ml-0 md:gap-2">
			<Button href="/submit" size="sm" class="hidden sm:inline-flex"><Plus aria-hidden="true" />Submit project</Button>
			{#if me && Account}
				<Account {me} />
			{:else}
				<Button href="/sign-in" variant="ghost" size="sm">Sign in</Button>
				<Button href="/register" variant="outline" size="sm" class="hidden sm:inline-flex">Register</Button>
			{/if}
			<!-- A native disclosure, so the menu also works before scripts load. -->
			<details bind:this={details} class="group lg:hidden">
				<summary class="hover:bg-muted flex size-9 list-none items-center justify-center rounded-md [&::-webkit-details-marker]:hidden">
					<MenuIcon class="size-5 group-open:hidden" aria-hidden="true" /><X class="hidden size-5 group-open:block" aria-hidden="true" /><span class="sr-only">Menu</span>
				</summary>
				<div class="bg-card absolute inset-x-0 top-full space-y-3 border-b p-4 shadow-lg">
					<div class="md:hidden">{@render search('search-mobile')}</div>
					<nav class="grid" aria-label="Mobile">
						{#each [...LINKS, ['/submit', 'Submit a project'], ...(me ? [['/dashboard', 'Dashboard'], ['/settings', 'Settings']] : [['/register', 'Register']])] as [href, label] (href)}
							<a {href} aria-current={current(href!) && 'page'} class="hover:bg-muted aria-[current]:text-primary rounded px-3 py-2.5 font-semibold">{label}</a>
						{/each}
					</nav>
				</div>
			</details>
		</div>
	</div>
</header>
