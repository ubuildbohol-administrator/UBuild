<script lang="ts">
	import '../app.css';
	import { PUBLIC_API_URL } from '$app/env/public';
	import { navigating, page } from '$app/state';
	import { look } from '#lib/look.svelte.ts';
	import type { Season } from '#lib/seasons.ts';
	import AskDialog from '#lib/components/AskDialog.svelte';
	import InstallApp from '#lib/components/InstallApp.svelte';
	import Logo from '#lib/components/Logo.svelte';
	import SeasonIntro from '#lib/components/SeasonIntro.svelte';
	import SiteHeader from '#lib/components/SiteHeader.svelte';
	import SlowPage from '#lib/components/SlowPage.svelte';
	import TabBar from '#lib/components/TabBar.svelte';
	import ThemeToggle from '#lib/components/ThemeToggle.svelte';
	import Toasts from '#lib/components/Toasts.svelte';

	let { data, children } = $props();
	// Lets automated tests (and nothing else) know that scripts have taken over the page.
	$effect(() => void (document.documentElement.dataset.ready = 'yes'));
	const season = $derived(look.chosen ?? (page.data.season as Season | undefined) ?? 'none');
	// The server writes this into the page; it changes here only when an administrator picks another theme.
	$effect(() => void (document.documentElement.dataset.season = season));
	let still = $state(false);
	$effect(() => void (still = localStorage.getItem('still') === 'yes'));
	/** The falling pieces, once this page has loaded and is idle. Nothing for people who asked for less motion or less data, or on weak devices. */
	async function falling() {
		if (typeof window === 'undefined') return;
		const { connection, deviceMemory = 8 } = navigator as Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number };
		if (matchMedia('(prefers-reduced-motion: reduce)').matches || connection?.saveData || deviceMemory < 2 || navigator.hardwareConcurrency < 3) return;
		if (document.readyState !== 'complete') await new Promise((done) => addEventListener('load', done, { once: true }));
		// Safari has no requestIdleCallback.
		await new Promise<unknown>((done) => ('requestIdleCallback' in window ? requestIdleCallback(done, { timeout: 4000 }) : setTimeout(done, 1200)));
		return (await import('#lib/components/Falling.svelte')).default;
	}
	function stir() {
		still = !still;
		localStorage.setItem('still', still ? 'yes' : 'no');
	}
	/** Pages about the visitor. On phones they end like an app's screens do, without the site's footer; the You tab has its links. */
	const own = $derived(/^\/(dashboard|settings|admin|submit|sign-in|register|forgot-password|reset-password)/.test(page.url.pathname));
	const notice = $derived.by(() => {
		const me = data.me;
		if (!me) return null;
		if (me.suspended) return { text: 'Your account is suspended, so you cannot publish, vote or review.', href: null };
		if (me.verification_status === 'pending') return { text: 'Your university affiliation is waiting for verification. Until then you can browse and prepare drafts.', href: null };
		if (me.verification_status === 'rejected') return { text: 'Your affiliation could not be verified. Check your details and send them again.', href: '/settings/identity?edit' };
		return null;
	});
</script>

<a href="#main" class="bg-primary text-primary-foreground sr-only z-[70] rounded-md px-4 py-2 focus:not-sr-only focus:fixed focus:top-2 focus:left-2">Skip to content</a>
{#if navigating.to}<div class="progress bg-primary fixed inset-x-0 top-[env(safe-area-inset-top)] z-[60] h-0.5 origin-left" role="progressbar" aria-label="Loading page"></div>{/if}

<div class="flex min-h-dvh flex-col pb-(--tabs)">
	<SiteHeader me={data.me} email={data.email} Account={data.Account} />
	{#if notice}
		<div class="wrap text-sm">
			<p class="panel px-5 py-3">{notice.text}{#if notice.href}{' '}<a class="link" href={notice.href}>Review your details</a>{/if}</p>
		</div>
	{/if}
	<main id="main" class="relative flex-1" tabindex="-1"><SlowPage>{@render children()}</SlowPage></main>
	<footer class="mt-20 {own ? 'max-lg:hidden' : ''}">
		<div class="wrap flex flex-wrap items-center justify-between gap-x-8 gap-y-5 py-10 text-sm">
			<div>
				<Logo />
				<p class="text-muted-foreground mt-1">Student innovation at the University of Bohol.</p>
			</div>
			<nav class="flex flex-wrap gap-x-5 gap-y-2" aria-label="Footer">
				<a class="hover:underline" href="/departments">Departments</a>
				<a class="hover:underline" href="/rules">Voting rules</a>
				<a class="hover:underline" href="/leaderboard/archive">Past winners</a>
				<a class="hover:underline" href="/tags">Tags</a>
				<a class="hover:underline" href="/privacy">Privacy</a>
			</nav>
			<div class="flex items-center gap-3">
				{#if season !== 'none'}<button type="button" class="hover:underline motion-reduce:hidden" onclick={stir}>{still ? 'Show falling decorations' : 'Stop falling decorations'}</button>{/if}
				<ThemeToggle />
			</div>
		</div>
	</footer>
</div>
<TabBar signedIn={!!data.me} />
<InstallApp />
{#if season !== 'none' && !still}{#key season}{#await falling() then Falling}{#if Falling}<Falling />{/if}{/await}{/key}{/if}
<AskDialog />
<Toasts />
<SeasonIntro {season} />
<svelte:head>
	<!-- Opens the connection early, so the first click does not wait for it. -->
	<link rel="preconnect" href={PUBLIC_API_URL} crossorigin="anonymous" />
	<meta property="og:site_name" content="UBuild" />
	<meta name="twitter:card" content="summary_large_image" />
	<!-- Projects and posts share a picture of their own. -->
	{#if !/^\/(projects|blog)\/./.test(page.url.pathname)}<meta property="og:image" content="{page.url.origin}/share.png" />{/if}
	{#if page.status >= 400}<meta name="robots" content="noindex" />{/if}
</svelte:head>

<style>
	/* Runs ahead quickly, then slows down until the page is there. */
	.progress {
		animation: progress 6s cubic-bezier(0.05, 0.9, 0.2, 1) forwards;
	}
	@keyframes progress {
		from {
			transform: scaleX(0);
		}
		to {
			transform: scaleX(0.95);
		}
	}
</style>
