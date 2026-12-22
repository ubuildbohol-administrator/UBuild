<script lang="ts">
	import { ago, dateTime } from '#lib/format.ts';
	import type { Review } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import PersonName from './PersonName.svelte';
	import RatingStars from './RatingStars.svelte';
	import { Button } from './ui/button/index.ts';

	let { review, onreport }: { review: Review; onreport?: () => void } = $props();
</script>

<article class="flex gap-3">
	<Avatar person={review.reviewer} class="size-9 text-xs" />
	<div class="min-w-0 flex-1">
		<header class="flex flex-wrap items-center gap-x-2 text-sm">
			<PersonName person={review.reviewer} class="font-semibold" />
			<DepartmentBadge department={review.reviewer.department} />
			<time datetime={review.created_at} title={dateTime(review.created_at)} class="text-muted-foreground">{ago(review.created_at)}</time>
			{#if review.edited}<span class="text-muted-foreground">(edited)</span>{/if}
		</header>
		<div class="mt-1 text-sm"><RatingStars rating={review.rating} /></div>
		<p class="mt-1 whitespace-pre-line">{review.body}</p>
		{#if onreport}<Button variant="ghost" size="sm" class="text-muted-foreground -ml-2" onclick={onreport}>Report</Button>{/if}
	</div>
</article>
