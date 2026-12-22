<script lang="ts">
	import Star from '@lucide/svelte/icons/star';
	import { refreshAll } from '$app/navigation';
	import { ApiError, messageOf, request } from '#lib/client.ts';
	import { count, plural } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { MyReview, PageMeta, ProjectDetail, Review } from '#lib/types.ts';
	import EmptyState from './EmptyState.svelte';
	import RatingStars from './RatingStars.svelte';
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
	const LABELS = ['', 'Poor', 'Fair', 'Good', 'Very good', 'Excellent'];
	const most = $derived(Math.max(1, ...project.rating_distribution));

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
		<div class="panel grid gap-4 p-4 sm:grid-cols-[auto_minmax(0,1fr)] sm:gap-8">
			<div>
				<p class="num text-4xl font-bold">{project.rating?.toFixed(1)}</p>
				<RatingStars rating={project.rating} />
				<p class="text-muted-foreground text-sm">{plural(project.review_count, 'review')}</p>
			</div>
			<dl class="num space-y-1 text-sm">
				{#each [5, 4, 3, 2, 1] as stars (stars)}
					{const n = $derived(project.rating_distribution[stars - 1] ?? 0)}
					<div class="flex items-center gap-3">
						<dt class="w-12 shrink-0">{stars} {stars === 1 ? 'star' : 'stars'}</dt>
						<dd class="flex flex-1 items-center gap-3">
							<span class="bg-muted h-2 flex-1 overflow-hidden rounded-sm" aria-hidden="true"><span class="bg-gold block h-full" style:width="{(n / most) * 100}%"></span></span>
							<span class="w-8 text-right">{count(n)}</span>
						</dd>
					</div>
				{/each}
			</dl>
		</div>
	{/if}

	{#if !signedIn}
		<p class="panel p-4"><a class="link" href={signInHref}>Sign in</a> to review this project.</p>
	{:else if blocked}
		<p class="panel text-muted-foreground p-4">{blocked}</p>
	{:else if writing}
		<form class="panel space-y-4 p-4" onsubmit={(event) => { event.preventDefault(); change('PUT', mine ? 'Review updated.' : 'Review published.'); }}>
			<fieldset>
				<legend class="text-sm font-semibold">Your rating</legend>
				<div class="mt-1 flex items-center">
					{#each [1, 2, 3, 4, 5] as value (value)}
						<label class="has-focus-visible:outline-ring cursor-pointer rounded-sm p-1 has-focus-visible:outline-2">
							<input type="radio" name="rating" {value} bind:group={rating} required class="sr-only" />
							<Star class="size-7 {value <= rating ? 'fill-gold text-gold' : 'text-input'}" aria-hidden="true" /><span class="sr-only">{value} {value === 1 ? 'star' : 'stars'}, {LABELS[value]}</span>
						</label>
					{/each}
					<span class="text-muted-foreground ml-2 text-sm">{LABELS[rating]}</span>
				</div>
			</fieldset>
			<div class="space-y-1.5">
				<label for="review-body" class="text-sm font-semibold">Your review</label>
				<textarea id="review-body" bind:value={body} minlength="10" maxlength="3000" required rows="4" class="field-input" aria-describedby="review-hint"></textarea>
				<p id="review-hint" class="text-muted-foreground text-sm">Say what works well and what could be better. At least 10 characters.</p>
			</div>
			{#if error}<p class="text-destructive text-sm font-medium" role="alert">{error}</p>{/if}
			<div class="flex flex-wrap gap-2">
				<Button type="submit" aria-busy={busy} disabled={busy || !rating}>{mine ? 'Save review' : 'Publish review'}</Button>
				<Button variant="outline" onclick={() => (writing = false)}>Cancel</Button>
				{#if mine}<Button variant="ghost" class="text-destructive sm:ml-auto" disabled={busy} onclick={() => confirm('Delete your review?') && change('DELETE', 'Review deleted.')}>Delete review</Button>{/if}
			</div>
		</form>
	{:else}
		<Button variant="outline" onclick={() => (writing = true)}>{mine ? 'Edit your review' : 'Write a review'}</Button>
	{/if}

	{#if reviews.length}
		<ul class="space-y-6">
			{#each reviews as review (review.id)}<li><ReviewCard {review} onreport={signedIn && !review.mine ? () => (reporting = review.id) : undefined} /></li>{/each}
		</ul>
		{#if reviews.length < initial.meta.total}<Button variant="outline" onclick={more}>Show more reviews</Button>{/if}
	{:else}
		<EmptyState title="No reviews yet" text="Reviews rate the finished work. They do not affect the leaderboard." />
	{/if}
</div>

{#if reporting}<ReportDialog type="review" id={reporting} bind:open={() => true, (open) => !open && (reporting = undefined)} />{/if}
