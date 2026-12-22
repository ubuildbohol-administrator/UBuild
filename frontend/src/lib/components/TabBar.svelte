<script lang="ts">
	import Compass from '@lucide/svelte/icons/compass';
	import House from '@lucide/svelte/icons/house';
	import Plus from '@lucide/svelte/icons/plus';
	import Trophy from '@lucide/svelte/icons/trophy';
	import UserRound from '@lucide/svelte/icons/user-round';
	import { navigating, page } from '$app/state';

	/** The main places, within reach of a thumb. Phones and tablets only; larger screens have them in the header. */
	let { signedIn }: { signedIn: boolean } = $props();
	const TABS = $derived([
		{ href: '/', label: 'Home', icon: House, on: /^\/$/ },
		{ href: '/discover', label: 'Discover', icon: Compass, on: /^\/(discover|projects|departments|tags)/ },
		{ href: '/submit', label: 'Submit', icon: Plus, on: /^\/submit/ },
		{ href: '/leaderboard', label: 'Ranking', icon: Trophy, on: /^\/leaderboard/ },
		signedIn
			? { href: '/dashboard', label: 'You', icon: UserRound, on: /^\/(dashboard|settings|admin)/ }
			: { href: '/sign-in', label: 'Sign in', icon: UserRound, on: /^\/(sign-in|register|forgot-password)/ }
	]);
	const path = $derived((navigating.to?.url ?? page.url).pathname);
</script>

<nav class="tabs bg-card/90 fixed inset-x-0 bottom-0 z-40 border-t backdrop-blur-xl select-none lg:hidden" aria-label="Tabs">
	<ul class="mx-auto grid h-16 max-w-lg grid-cols-5 px-1">
		{#each TABS as { href, label, icon: Icon, on } (label)}
			{const current = $derived(on.test(path))}
			<li>
				<a {href} draggable="false" aria-current={current ? 'page' : undefined} class="flex h-full flex-col items-center justify-center gap-0.5 text-xs font-semibold transition-transform active:scale-92 {current ? 'text-primary' : 'text-muted-foreground'}">
					<span class="flex h-8 w-14 items-center justify-center rounded-full transition-colors {href === '/submit' ? 'bg-primary text-primary-foreground' : current ? 'bg-primary/12' : ''}"><Icon class="size-5.5" aria-hidden="true" /></span>{label}
				</a>
			</li>
		{/each}
	</ul>
</nav>

<style>
	.tabs {
		padding-bottom: env(safe-area-inset-bottom);
		-webkit-touch-callout: none;
	}
</style>
