<script lang="ts">
	import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
	import MenuIcon from '@lucide/svelte/icons/menu';
	import Plus from '@lucide/svelte/icons/plus';
	import Search from '@lucide/svelte/icons/search';
	import Smartphone from '@lucide/svelte/icons/smartphone';
	import X from '@lucide/svelte/icons/x';
	import { afterNavigate } from '$app/navigation';
	import { navigating, page } from '$app/state';
	import { install, startInstall } from '#lib/install.svelte.ts';
	import type { Me } from '#lib/types.ts';
	import type AccountMenus from './AccountMenus.svelte';
	import Logo from './Logo.svelte';
	import { Button } from './ui/button/index.ts';

	/** `Account` is loaded only for signed-in people; see +layout.ts. */
	let { me, email, Account }: { me: Me | null; email: string; Account: typeof AccountMenus | null } = $props();
	const LINKS = [
		['/discover', 'Discover'],
		['/spotlight', 'Spotlight'],
		['/leaderboard', 'Leaderboard'],
		['/people', 'People'],
		['/blog', 'Blog']
	] as const;
	// Follows the click at once, before the page has arrived.
	const path = $derived((navigating.to?.url ?? page.url).pathname);
	const current = (href: string) => path === href || path.startsWith(`${href}/`) || undefined;

	let details = $state<HTMLDetailsElement>();
	afterNavigate(() => details?.removeAttribute('open'));
</script>

{#snippet search(id: string)}
	<form action="/discover" role="search" class="relative w-full">
		<Search class="text-muted-foreground pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2" aria-hidden="true" />
		<input {id} type="search" name="q" maxlength="100" placeholder="Search" aria-label="Search all projects" class="field-input field-soft !min-h-10 !rounded-full !py-1.5 !pl-10" />
	</form>
{/snippet}

<header class="bg-background/80 sticky top-0 z-40 pt-[env(safe-area-inset-top)] backdrop-blur-xl">
	<div class="wrap flex h-18 items-center gap-2 lg:gap-6">
		<a href="/" aria-label="UBuild, home"><Logo /></a>
		<nav class="hidden items-center gap-1 lg:flex" aria-label="Main">
			{#each LINKS as [href, label] (href)}
				<a {href} aria-current={current(href) && 'page'} class="text-muted-foreground hover:text-foreground aria-[current]:bg-card aria-[current]:text-foreground aria-[current]:shadow-lift flex h-10 items-center rounded-full px-3.5 text-sm font-semibold transition-colors">{label}</a>
			{/each}
		</nav>
		<div class="ml-auto hidden max-w-60 flex-1 md:block lg:hidden xl:block">{@render search('search')}</div>
		<div class="ml-auto flex items-center gap-1 md:ml-0 md:gap-2 lg:ml-auto xl:ml-0">
			<Button href="/discover" variant="ghost" size="icon" class="hidden lg:inline-flex xl:hidden"><Search aria-hidden="true" /><span class="sr-only">Search projects</span></Button>
			<Button href="/submit" class="hidden sm:inline-flex"><Plus aria-hidden="true" />Submit project</Button>
			{#if me && Account}
				<Button href="/dashboard" variant="ghost" class="aria-[current]:bg-card aria-[current]:shadow-lift hidden lg:inline-flex lg:max-xl:size-10 lg:max-xl:px-0" aria-current={current('/dashboard') && 'page'}><LayoutDashboard aria-hidden="true" /><span class="lg:max-xl:sr-only">Dashboard</span></Button>
				<Account {me} {email} />
			{:else}
				<Button href="/sign-in" variant="ghost">Sign in</Button>
				<Button href="/register" variant="ghost" class="bg-card hidden sm:inline-flex lg:hidden xl:inline-flex">Register</Button>
			{/if}
			<!-- A native disclosure, so the menu also works before scripts load. -->
			<details bind:this={details} class="group lg:hidden">
				<summary class="hover:bg-muted flex size-10 list-none items-center justify-center rounded-full [&::-webkit-details-marker]:hidden">
					<MenuIcon class="size-5 group-open:hidden" aria-hidden="true" /><X class="hidden size-5 group-open:block" aria-hidden="true" /><span class="sr-only">Menu</span>
				</summary>
				<div class="bg-card absolute inset-x-3 top-full space-y-3 rounded-xl p-4 shadow-xl">
					<div class="md:hidden">{@render search('search-mobile')}</div>
					<nav class="grid" aria-label="Mobile">
						{#each [...LINKS, ['/departments', 'Departments'], ['/submit', 'Submit a project'], ...(me ? [['/dashboard', 'Dashboard'], ['/settings', 'Settings']] : [['/register', 'Register']])] as [href, label] (href)}
							<a {href} aria-current={current(href!) && 'page'} class="hover:bg-muted aria-[current]:text-primary rounded-md px-3 py-2.5 font-semibold">{label}</a>
						{/each}
					</nav>
					{#if install.possible}<Button variant="outline" class="w-full" onclick={() => { details?.removeAttribute('open'); startInstall(); }}><Smartphone aria-hidden="true" />Install the app</Button>{/if}
				</div>
			</details>
		</div>
	</div>
</header>
