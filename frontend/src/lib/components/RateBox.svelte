<script lang="ts">
	import { refreshAll } from '$app/navigation';
	import { messageOf, request } from '#lib/client.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { MyReview, ProjectDetail } from '#lib/types.ts';
	import RateStars from './RateStars.svelte';
	import RatingStars from './RatingStars.svelte';

	/** The stars beside the vote button. Written reviews stay further down the page. */
	type Props = { project: ProjectDetail; mine: MyReview | null | undefined; blocked?: string; signInHref?: string };
	let { project, mine, blocked, signInHref }: Props = $props();
	let value = $derived(mine?.rating ?? 0);
	let busy = $state(false);

	async function rate(stars: number) {
		const before = value;
		if (stars === before) return;
		value = stars;
		busy = true;
		try {
			await request('PUT', `/projects/${project.id}/review`, { rating: stars, body: mine?.body ?? '' });
			toast('Your rating was saved.');
			await refreshAll();
		} catch (error) {
			value = before;
			toast(messageOf(error), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<section class="panel space-y-3 p-5" aria-label="Stars">
	<a href="#reviews" class="block text-sm hover:underline"><RatingStars rating={project.rating} count={project.review_count} /></a>
	{#if signInHref}<p class="text-sm"><a class="link" href={signInHref}>Sign in</a> to rate this project.</p>
	{:else if blocked}<p class="text-muted-foreground text-sm">{blocked}</p>
	{:else}<div><p class="font-semibold">{mine ? 'Your rating' : 'Rate this project'}</p><div class="-ml-1.5"><RateStars {value} busy={busy || mine === undefined} onrate={rate} /></div>{#if !mine?.body}<a class="link text-sm" href="#reviews">Write a review</a>{/if}</div>{/if}
</section>
