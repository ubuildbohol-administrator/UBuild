<script lang="ts">
	import Flag from '@lucide/svelte/icons/flag';
	import { page } from '$app/state';
	import { PUBLIC_API_URL } from '$app/env/public';
	import BookmarkButton from '#lib/components/BookmarkButton.svelte';
	import ProjectView from '#lib/components/ProjectView.svelte';
	import RateBox from '#lib/components/RateBox.svelte';
	import ReportDialog from '#lib/components/ReportDialog.svelte';
	import ReviewSection from '#lib/components/ReviewSection.svelte';
	import SkeletonLoader from '#lib/components/SkeletonLoader.svelte';
	import ShareButton from '#lib/components/ShareButton.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import VoteButton from '#lib/components/VoteButton.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { request } from '#lib/client.ts';
	import type { Language } from '#lib/types.ts';

	let { data } = $props();
	const project = $derived(data.project);
	const me = $derived(data.me);
	// Null while the reviews and the reader's own votes are still on their way; see +page.ts.
	// A refresh of the same project keeps what is already on screen until the new copy arrives.
	let shown: { id: string; rest: Awaited<typeof data.rest> } | undefined;
	let rest = $derived(!(data.rest instanceof Promise) ? data.rest : shown?.id === data.project.id ? shown.rest : null);
	$effect(() => {
		if (rest) shown = { id: data.project.id, rest };
	});
	let failed = $derived.by(() => (data.rest, false));
	$effect(() => {
		const { rest: coming } = data;
		if (!(coming instanceof Promise)) return;
		coming.then(
			(value) => coming === data.rest && (rest = value),
			() => coming === data.rest && (failed = true)
		);
	});
	const viewer = $derived(rest?.viewer);
	const signIn = $derived(`/sign-in?next=${encodeURIComponent(page.url.pathname)}`);
	let reporting = $state(false);

	/** The API enforces all of this; the page only explains it. */
	const limited = $derived(
		!me ? undefined : me.suspended ? 'Your account is suspended.' : me.verification_status !== 'verified' ? 'This opens once your university affiliation is verified.' : undefined
	);
	const outsider = $derived((what: string) => limited ?? (viewer?.member ? `You are part of this project, so you cannot ${what} it.` : undefined));

	// Counted once per reader and day by the API; done from the browser so previews and crawlers do not count.
	const id = $derived(project.id);
	$effect(() => {
		request('POST', `/projects/${id}/views`).catch(() => {});
	});
	// Read after the page is up, so a slow GitHub never holds it back. Without an answer the page simply has no language bar.
	const languagesOf = $derived(project.links.github_url && `/projects/${project.slug}/languages`);
	let languages = $state.raw<Language[]>([]);
	$effect(() => {
		languages = [];
		if (!languagesOf) return;
		const gone = new AbortController();
		fetch(languagesOf, { signal: gone.signal })
			.then(async (response) => response.ok && (languages = await response.json()))
			.catch(() => {});
		return () => gone.abort();
	});
	const image = $derived(project.images.find((i) => i.is_cover) ?? project.images[0]);
</script>

<svelte:head>
	<title>{project.title} | UBuild</title>
	<meta name="description" content={project.short_description} />
	<link rel="canonical" href="{page.url.origin}/projects/{project.slug}" />
	<meta property="og:title" content={project.title} />
	<meta property="og:description" content={project.short_description} />
	<meta property="og:type" content="article" />
	<meta property="og:image" content={image ? `${PUBLIC_API_URL}/v1/media/images/${image.id}/card` : `${page.url.origin}/share.png`} />
</svelte:head>

{#snippet vote()}
	<VoteButton
		projectId={project.id}
		voted={viewer?.voted ?? false}
		votes={viewer?.votes ?? project.votes}
		weekVotes={viewer?.week_votes ?? project.week_votes}
		blocked={outsider('vote for')}
		signInHref={me ? undefined : signIn}
	/>
	<div class="mt-4"><RateBox {project} mine={rest?.mine} blocked={outsider('rate')} signInHref={me ? undefined : signIn} /></div>
{/snippet}

{#snippet actions()}
	<div class="grid grid-cols-2 gap-2">
		<BookmarkButton projectId={project.id} bookmarked={viewer?.bookmarked ?? false} signInHref={me ? undefined : signIn} />
		<ShareButton title={project.title} />
	</div>
	{#if viewer?.member}<Button variant="outline" class="w-full" href="/dashboard/projects/{project.id}">Manage project</Button>
	{:else if me}<Button variant="ghost" size="sm" class="text-muted-foreground w-full" onclick={() => (reporting = true)}><Flag aria-hidden="true" />Report this project</Button>{/if}
{/snippet}

{#snippet waiting(label: string)}
	{#if failed}<p>This part did not load. <button type="button" class="link" onclick={() => location.reload()}>Try again</button></p>
	{:else}<SkeletonLoader {label} />{/if}
{/snippet}

<ProjectView {project} {languages} {vote} {actions}>
	<section id="reviews" class="panel p-5 sm:p-7" aria-labelledby="reviews-title">
		<h2 id="reviews-title" class="mb-4">Ratings and reviews</h2>
		{#if rest}<ReviewSection {project} initial={rest.reviews} mine={rest.mine} signedIn={!!me} blocked={outsider('rate')} signInHref={signIn} />
		{:else}{@render waiting('Loading reviews')}{/if}
	</section>
</ProjectView>
{#if project.related.length}
	<section class="wrap pt-8" aria-labelledby="related"><h2 id="related" class="mb-4">Related projects</h2><ProjectGrid projects={project.related} /></section>
{/if}
{#if reporting}<ReportDialog type="project" id={project.id} bind:open={reporting} />{/if}
