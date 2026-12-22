<script lang="ts">
	import ChevronUp from '@lucide/svelte/icons/chevron-up';
	import { messageOf, request } from '#lib/client.ts';
	import { count, plural } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { VoteResult } from '#lib/types.ts';

	type Props = {
		projectId: string;
		voted: boolean;
		votes: number;
		weekVotes: number;
		/** Why this person cannot vote, if they cannot. */
		blocked?: string;
		signInHref?: string;
	};
	let { projectId, voted, votes, weekVotes, blocked, signInHref }: Props = $props();

	// Shown at once and corrected by the server's answer; an error puts the old numbers back.
	let current = $derived({ voted, votes, week_votes: weekVotes });
	let busy = $state(false);

	async function toggle(event: SubmitEvent) {
		event.preventDefault();
		if (busy) return;
		const before = current;
		const step = before.voted ? -1 : 1;
		busy = true;
		current = { voted: !before.voted, votes: before.votes + step, week_votes: Math.max(0, before.week_votes + step) };
		try {
			current = (await request<VoteResult>(before.voted ? 'DELETE' : 'PUT', `/projects/${projectId}/vote`)).data;
		} catch (error) {
			current = before;
			toast(messageOf(error), 'error');
		} finally {
			busy = false;
		}
	}
	const id = $props.id(); // the page shows this button twice, once per layout
	const look = 'flex w-full items-stretch overflow-hidden rounded-lg border text-left transition-colors';
</script>

{#snippet stub(label: string)}
	<span class="flex items-center justify-center px-4 transition-colors {current.voted ? 'bg-primary text-primary-foreground' : 'bg-muted'}"><ChevronUp class="size-6" strokeWidth={2.5} aria-hidden="true" /></span>
	<span class="flex flex-1 items-center justify-between gap-3 px-4 py-3">
		<span class="font-semibold">{label}</span>
		<span class="num text-2xl font-bold" aria-hidden="true">{count(current.votes)}</span>
	</span>
{/snippet}

<div>
	{#if signInHref}
		<a href={signInHref} class="{look} bg-card hover:border-primary">{@render stub('Sign in to upvote')}</a>
	{:else}
		<form method="POST" action="?/vote" onsubmit={toggle}>
			<input type="hidden" name="active" value={current.voted ? '' : 'yes'} />
			<button
				disabled={!!blocked}
				aria-pressed={current.voted}
				aria-describedby={blocked ? `${id}-blocked` : undefined}
				class="{look} bg-card hover:border-primary disabled:hover:border-border disabled:opacity-70 {current.voted ? 'border-primary' : ''}"
			>
				{@render stub(current.voted ? 'Upvoted' : 'Upvote')}
			</button>
		</form>
	{/if}
	{#if blocked}<p id="{id}-blocked" class="text-muted-foreground mt-2 text-sm">{blocked}</p>{/if}
	<p class="text-muted-foreground num mt-2 text-sm" aria-live="polite">{plural(current.votes, 'vote')} in total, {count(current.week_votes)} this week</p>
</div>
