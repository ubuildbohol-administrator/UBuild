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
	let rating = $derived(mine?.rating ?? 0);
	let body = $derived(mine?.body ?? '');
	let writing = $state(false);
	let busy = $state(false);
	let error = $state('');
	let reporting = $state<string>();

	async function change(method: 'PUT' | 'DELETE', done: string) {
		busy = true;
		error = '';
		try {
			await request(method, `/projects/${project.id}/review`, method === 'PUT' ? { rating, body } : undefined);
			writing = false;
			toast(done);
			await refreshAll();
		} catch (cause) {
			error = cause instanceof ApiError && cause.body.fields ? Object.values(cause.body.fields).join(' ') : messageOf(cause);
		} finally {
			busy = false;
		}
	}
	/** Stars count at once. While someone is writing, they wait for the text. */
	async function rate(stars: number) {
		const before = rating;
		rating = stars;
		if (writing || stars === before) return;
		await change('PUT', 'Your rating was saved.');
		if (error) {
			rating = before;
			toast(error, 'error');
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
		<p class="panel p-4"><a class="link" href={signInHref}>Sign in</a> to rate this project.</p>
	{:else if blocked}
		<p class="panel text-muted-foreground p-4">{blocked}</p>
	{:else}
		<div class="panel space-y-4 p-5">
			<div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
				<div><h3 class="text-base">{mine ? 'Your rating' : 'Rate this project'}</h3><div class="-ml-1.5"><RateStars value={rating} {busy} onrate={rate} /></div></div>
				{#if !writing}
					<div class="flex flex-wrap gap-2">
						<Button variant="outline" onclick={() => (writing = true)}>{mine?.body ? 'Edit your review' : 'Write a review'}</Button>
						{#if mine}<Button variant="ghost" disabled={busy} onclick={remove}>Remove</Button>{/if}
					</div>
				{/if}
			</div>
			{#if writing}
				<form class="space-y-4" onsubmit={(event) => { event.preventDefault(); change('PUT', mine?.body ? 'Review updated.' : 'Review published.'); }}>
					<div class="space-y-1.5">
						<label for="review-body" class="text-sm font-semibold">Your review</label>
						<textarea id="review-body" bind:value={body} minlength="10" maxlength="3000" required rows="4" class="field-input" aria-describedby="review-hint"></textarea>
						<p id="review-hint" class="text-muted-foreground text-sm">{rating ? 'Say what works well and what could be better. At least 10 characters.' : 'Choose your stars above, then say what works well and what could be better.'}</p>
					</div>
					{#if error}<p class="text-destructive text-sm font-medium" role="alert">{error}</p>{/if}
					<div class="flex flex-wrap gap-2">
						<Button type="submit" aria-busy={busy} disabled={busy || !rating}>{mine?.body ? 'Save review' : 'Publish review'}</Button>
						<Button variant="outline" onclick={() => { writing = false; rating = mine?.rating ?? 0; body = mine?.body ?? ''; }}>Cancel</Button>
					</div>
				</form>
			{/if}
		</div>
	{/if}

	{#if reviews.length}
		<ul class="space-y-6">
			{#each reviews as review (review.id)}<li><ReviewCard {review} onreport={signedIn && !review.mine ? () => (reporting = review.id) : undefined} /></li>{/each}
		</ul>
		{#if reviews.length < initial.meta.total}<Button variant="outline" onclick={more}>Show more reviews</Button>{/if}
	{:else if !project.review_count}
		<EmptyState title="No ratings yet" text="Be the first to say how good the finished work is. Stars are separate from votes." />
	{/if}
</div>

{#if reporting}<ReportDialog type="review" id={reporting} bind:open={() => true, (open) => !open && (reporting = undefined)} />{/if}
