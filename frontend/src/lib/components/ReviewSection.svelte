<script lang="ts">
	import Star from '@lucide/svelte/icons/star';
	import { refreshAll } from '$app/navigation';
	import { ask } from '#lib/ask.svelte.ts';
	import { ApiError, messageOf, request } from '#lib/client.ts';
	import { count, plural } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { MyReview, PageMeta, ProjectDetail, Review } from '#lib/types.ts';
	import EmptyState from './EmptyState.svelte';
	import RateStars from './RateStars.svelte';
	import ReportDialog from './ReportDialog.svelte';
	import ReviewCard from './ReviewCard.svelte';
	import { Button } from './ui/button/index.ts';

	type Props = {
		project: ProjectDetail;
		initial: { data: Review[]; meta: PageMeta };
		mine: MyReview | null;
		signedIn: boolean;
		blocked?: string;
		signInHref: string;
	};
	let { project, initial, mine, signedIn, blocked, signInHref }: Props = $props();

	let reviews = $derived(initial.data);
	let pageNo = $derived(initial.meta.page);
	// Two steps, so a refresh that brings the same review back does not clear what is being typed.
	const savedRating = $derived(mine?.rating ?? 0);
	const savedBody = $derived(mine?.body ?? '');
	let rating = $derived(savedRating);
	let body = $derived(savedBody);
	let editing = $state(false);
	const writing = $derived(editing || !savedBody);
	let busy = $state(false);
	let error = $state('');
	let reporting = $state<string>();

	async function change(method: 'PUT' | 'DELETE', done: string) {
		busy = true;
		error = '';
		try {
			await request(method, `/projects/${project.id}/review`, method === 'PUT' ? { rating, body } : undefined);
			editing = false;
			toast(done);
			await refreshAll();
		} catch (cause) {
			error = cause instanceof ApiError && cause.body.fields ? Object.values(cause.body.fields).join(' ') : messageOf(cause);
		} finally {
			busy = false;
		}
	}
	async function remove() {
		const sure = await ask({ title: 'Remove your rating?', text: mine?.body ? 'Your written review is deleted too.' : 'You can rate this project again later.', confirm: 'Remove', danger: true });
		if (sure) await change('DELETE', 'Your rating was removed.');
	}
	async function more() {
		try {
			const next = await request<Review[]>('GET', `/projects/${project.id}/reviews?page=${pageNo + 1}`);
			reviews = [...reviews, ...next.data.filter((r) => !reviews.some((x) => x.id === r.id))];
			pageNo++;
		} catch (cause) {
			toast(messageOf(cause), 'error');
		}
	}
</script>

<div class="space-y-6">
	{#if project.review_count}
		<div class="panel grid items-center gap-5 p-5 sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-10">
			<div class="flex items-center gap-4 sm:block sm:text-center">
				<p class="num text-6xl leading-none font-bold tracking-tight">{project.rating?.toFixed(1)}</p>
				<div class="text-sm sm:mt-2"><p class="font-semibold">out of 5</p><p class="num text-muted-foreground">{plural(project.review_count, 'rating')}</p></div>
			</div>
			<dl class="num space-y-1.5 text-sm">
				{#each [5, 4, 3, 2, 1] as stars (stars)}
					{const n = $derived(project.rating_distribution[stars - 1] ?? 0)}
					<div class="flex items-center gap-3">
						<dt class="flex w-20 shrink-0 justify-end"><span class="sr-only">{stars} {stars === 1 ? 'star' : 'stars'}</span>{#each { length: stars } as _, i (i)}<Star class="fill-gold text-gold size-3.5" aria-hidden="true" />{/each}</dt>
						<dd class="flex flex-1 items-center gap-3">
							<span class="bg-muted h-1.5 flex-1 overflow-hidden rounded-full" aria-hidden="true"><span class="bg-gold block h-full rounded-full" style:width="{(n / project.review_count) * 100}%"></span></span>
							<span class="text-muted-foreground w-8 text-right">{count(n)}</span>
						</dd>
					</div>
				{/each}
			</dl>
		</div>
	{/if}

	{#if !signedIn}
		<p class="panel p-4"><a class="link" href={signInHref}>Sign in</a> to rate and review this project.</p>
	{:else if blocked}
		<p class="panel text-muted-foreground p-4">{blocked}</p>
	{:else}
		<form class="panel space-y-3 p-5" onsubmit={(event) => { event.preventDefault(); change('PUT', 'Your review was saved.'); }}>
			<div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
				<div><h3 class="text-base">{savedBody ? 'Your review' : 'Write a review'}</h3><div class="-ml-1.5"><RateStars value={rating} {busy} onrate={(stars) => { rating = stars; editing = true; }} /></div></div>
				{#if !writing}<div class="flex gap-2"><Button variant="outline" onclick={() => (editing = true)}>Edit</Button><Button variant="ghost" disabled={busy} onclick={remove}>Remove</Button></div>{/if}
			</div>
			{#if writing}
				<label for="review-body" class="sr-only">Your review</label>
				<textarea id="review-body" bind:value={body} minlength="10" maxlength="3000" rows="3" class="field-input field-sizing-content min-h-24 resize-none" placeholder="What works well? What could be better?"></textarea>
				{#if error}<p class="text-destructive text-sm font-medium" role="alert">{error}</p>{/if}
				<div class="flex flex-wrap items-center gap-2">
					<Button type="submit" aria-busy={busy} disabled={busy || !rating || (rating === savedRating && body.trim() === savedBody)}>{savedBody ? 'Save review' : 'Post review'}</Button>
					{#if savedBody}<Button variant="outline" onclick={() => { editing = false; rating = savedRating; body = savedBody; }}>Cancel</Button>
					{:else if mine}<Button variant="ghost" disabled={busy} onclick={remove}>Remove</Button>{/if}
					{#if !rating}<span class="text-muted-foreground text-sm">Choose your stars first.</span>{/if}
				</div>
			{/if}
		</form>
	{/if}

	{#if reviews.length}
		<ul class="space-y-6">
			{#each reviews as review (review.id)}<li><ReviewCard {review} onreport={signedIn && !review.mine ? () => (reporting = review.id) : undefined} /></li>{/each}
		</ul>
		{#if reviews.length < initial.meta.total}<Button variant="outline" onclick={more}>Show more reviews</Button>{/if}
	{:else if !project.review_count}
		<EmptyState title="No reviews yet" text="Be the first to give stars and say what you think." />
	{/if}
</div>

{#if reporting}<ReportDialog type="review" id={reporting} bind:open={() => true, (open) => !open && (reporting = undefined)} />{/if}
