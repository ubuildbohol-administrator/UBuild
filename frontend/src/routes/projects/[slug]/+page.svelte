<script lang="ts">
	import Flag from '@lucide/svelte/icons/flag';
	import { page } from '$app/state';
	import { PUBLIC_API_URL } from '$app/env/public';
	import BookmarkButton from '#lib/components/BookmarkButton.svelte';
	import CommentThread from '#lib/components/CommentThread.svelte';
	import ProjectView from '#lib/components/ProjectView.svelte';
	import ReportDialog from '#lib/components/ReportDialog.svelte';
	import ReviewSection from '#lib/components/ReviewSection.svelte';
	import ShareButton from '#lib/components/ShareButton.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import VoteButton from '#lib/components/VoteButton.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { request } from '#lib/client.ts';

	let { data } = $props();
	const project = $derived(data.project);
	const me = $derived(data.me);
	const signIn = $derived(`/sign-in?next=${encodeURIComponent(page.url.pathname)}`);
	let reporting = $state(false);

	/** The API enforces all of this; the page only explains it. */
	const limited = $derived(
		!me ? undefined : me.suspended ? 'Your account is suspended.' : me.verification_status !== 'verified' ? 'This opens once your university affiliation is verified.' : undefined
	);
	const outsider = $derived((what: string) => limited ?? (data.viewer?.member ? `You are part of this project, so you cannot ${what} it.` : undefined));

	// Counted once per reader and day by the API; done from the browser so previews and crawlers do not count.
	const id = $derived(project.id);
	$effect(() => {
		request('POST', `/projects/${id}/views`).catch(() => {});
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
	{#if image}<meta property="og:image" content="{PUBLIC_API_URL}/v1/media/images/{image.id}/card" />{/if}
</svelte:head>

{#snippet vote()}
	<VoteButton
		projectId={project.id}
		voted={data.viewer?.voted ?? false}
		votes={data.viewer?.votes ?? project.votes}
		weekVotes={data.viewer?.week_votes ?? project.week_votes}
		blocked={outsider('vote for')}
		signInHref={me ? undefined : signIn}
	/>
{/snippet}

{#snippet actions()}
	<div class="grid grid-cols-2 gap-2">
		<BookmarkButton projectId={project.id} bookmarked={data.viewer?.bookmarked ?? false} signInHref={me ? undefined : signIn} />
		<ShareButton title={project.title} />
	</div>
	{#if data.viewer?.member}<Button variant="outline" class="w-full" href="/dashboard/projects/{project.id}">Manage project</Button>
	{:else if me}<Button variant="ghost" size="sm" class="text-muted-foreground w-full" onclick={() => (reporting = true)}><Flag aria-hidden="true" />Report this project</Button>{/if}
{/snippet}

<ProjectView {project} {vote} {actions}>
	<section id="comments" class="panel p-5 sm:p-7" aria-labelledby="comments-title">
		<h2 id="comments-title" class="mb-4">Comments</h2>
		<CommentThread projectId={project.id} initial={data.comments} signedIn={!!me} blocked={limited} staff={!!me && me.role !== 'member'} signInHref={signIn} />
	</section>
	<section id="reviews" class="panel p-5 sm:p-7" aria-labelledby="reviews-title">
		<h2 id="reviews-title" class="mb-4">Reviews</h2>
		<ReviewSection {project} initial={data.reviews} mine={data.mine} signedIn={!!me} blocked={outsider('review')} signInHref={signIn} />
	</section>
</ProjectView>
{#if project.related.length}
	<section class="wrap pt-8" aria-labelledby="related"><h2 id="related" class="mb-4">Related projects</h2><ProjectGrid projects={project.related} /></section>
{/if}
{#if reporting}<ReportDialog type="project" id={project.id} bind:open={reporting} />{/if}
