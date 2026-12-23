<script lang="ts">
	import Ellipsis from '@lucide/svelte/icons/ellipsis';
	import ThumbsUp from '@lucide/svelte/icons/thumbs-up';
	import { ask } from '#lib/ask.svelte.ts';
	import { messageOf, request } from '#lib/client.ts';
	import { ago, dateTime, plural } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { Comment, PageMeta } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import CommentForm from './CommentForm.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import EmptyState from './EmptyState.svelte';
	import PersonName from './PersonName.svelte';
	import ReportDialog from './ReportDialog.svelte';
	import SkeletonLoader from './SkeletonLoader.svelte';
	import { Button } from './ui/button/index.ts';
	import * as Menu from './ui/dropdown-menu/index.ts';

	type Props = {
		projectId: string;
		initial: { data: Comment[]; meta: PageMeta };
		signedIn: boolean;
		/** Why this person cannot comment, if they cannot. */
		blocked?: string;
		staff: boolean;
		signInHref: string;
	};
	let { projectId, initial, signedIn, blocked, staff, signInHref }: Props = $props();

	let comments = $derived(initial.data);
	let total = $derived(initial.meta.total);
	let pageNo = $state(1);
	let sort = $state('newest');
	let loading = $state(false);
	let replyTo = $state<string>();
	let editing = $state<string>();
	let reporting = $state<string>();

	async function load(next: number) {
		loading = true;
		try {
			const result = await request<Comment[]>('GET', `/projects/${projectId}/comments?sort=${sort}&page=${next}`);
			// Someone may have posted between two pages, which shifts the list; skip what is already shown.
			const seen = new Set(next === 1 ? [] : comments.map((c) => c.id));
			comments = [...(next === 1 ? [] : comments), ...result.data.filter((c) => !seen.has(c.id))];
			total = result.meta.total;
			pageNo = next;
		} catch (error) {
			toast(messageOf(error), 'error');
		} finally {
			loading = false;
		}
	}
	function update(id: string, change: (comment: Comment) => Comment | null) {
		const apply = (all: Comment[]): Comment[] =>
			all.flatMap((c) => {
				const next = c.id === id ? change(c) : { ...c, replies: apply(c.replies) };
				return next && !(next.deleted && !next.replies.length) ? [next] : [];
			});
		comments = apply(comments);
	}
	async function post(body: string, parent?: string) {
		const { data } = await request<Comment>('POST', `/projects/${projectId}/comments`, { body, parent_id: parent ?? null });
		if (parent) update(parent, (c) => ({ ...c, replies: [...c.replies, data] }));
		else {
			comments = [data, ...comments];
			total++;
		}
		replyTo = undefined;
	}
	async function save(comment: Comment, body: string) {
		await request('PUT', `/comments/${comment.id}`, { body });
		update(comment.id, (c) => ({ ...c, body, edited: true }));
		editing = undefined;
	}
	async function helpful(comment: Comment) {
		const flip = () => update(comment.id, (c) => ({ ...c, voted: !c.voted, helpful_count: c.helpful_count + (c.voted ? -1 : 1) }));
		flip();
		try {
			await request(comment.voted ? 'DELETE' : 'PUT', `/comments/${comment.id}/vote`);
		} catch (error) {
			flip();
			toast(messageOf(error), 'error');
		}
	}
	async function remove(comment: Comment) {
		if (!(await ask({ title: 'Delete this comment?', text: 'This cannot be undone.', confirm: 'Delete', danger: true }))) return;
		try {
			await (comment.mine ? request('DELETE', `/comments/${comment.id}`) : request('POST', `/admin/content/comment/${comment.id}/removal`, { reason: null }));
			// The thread stays in place around its replies.
			update(comment.id, (c) => ({ ...c, deleted: true, body: '', author: null }));
			toast('Comment deleted.');
		} catch (error) {
			toast(messageOf(error), 'error');
		}
	}
</script>

{#snippet item(comment: Comment, reply: boolean)}
	<li id="comment-{comment.id}">
		<article class="flex gap-3">
			{#if comment.author}<Avatar person={comment.author} class={reply ? 'size-7 text-[0.625rem]' : 'size-9 text-xs'} />
			{:else}<span class="bg-muted shrink-0 rounded-full {reply ? 'size-7' : 'size-9'}" aria-hidden="true"></span>{/if}
			<div class="min-w-0 flex-1">
				{#if comment.deleted}
					<p class="text-muted-foreground pt-1.5 text-sm italic">This comment was removed.</p>
				{:else}
					<header class="flex flex-wrap items-center gap-x-2 text-sm">
						{#if comment.author}
							<PersonName person={comment.author} class="font-semibold" />
							<DepartmentBadge department={comment.author.department} />
						{:else}<span class="font-semibold">Former member</span>{/if}
						<time datetime={comment.created_at} title={dateTime(comment.created_at)} class="text-muted-foreground">{ago(comment.created_at)}</time>
						{#if comment.edited}<span class="text-muted-foreground">(edited)</span>{/if}
					</header>
					{#if editing === comment.id}
						<CommentForm label="Edit your comment" initial={comment.body} button="Save" onsend={(body) => save(comment, body)} oncancel={() => (editing = undefined)} />
					{:else}
						<p class="mt-1 whitespace-pre-line">{comment.body}</p>
						<div class="text-muted-foreground mt-1 -ml-2 flex items-center gap-1 text-sm">
							<Button variant="ghost" size="sm" aria-pressed={comment.voted} disabled={!signedIn || !!blocked || comment.mine} onclick={() => helpful(comment)}>
								<ThumbsUp class={comment.voted ? 'text-primary fill-current' : ''} aria-hidden="true" />Helpful{#if comment.helpful_count}<span class="num">{comment.helpful_count}</span>{/if}
							</Button>
							{#if !reply && signedIn && !blocked}<Button variant="ghost" size="sm" onclick={() => (replyTo = replyTo === comment.id ? undefined : comment.id)}>Reply</Button>{/if}
							{#if signedIn}
								<Menu.Root>
									<Menu.Trigger>
										{#snippet child({ props })}<Button variant="ghost" size="icon-sm" {...props}><Ellipsis aria-hidden="true" /><span class="sr-only">More for this comment</span></Button>{/snippet}
									</Menu.Trigger>
									<Menu.Content align="start">
										{#if comment.mine && !blocked}<Menu.Item onSelect={() => (editing = comment.id)}>Edit</Menu.Item>{/if}
										{#if comment.mine || staff}<Menu.Item onSelect={() => remove(comment)}>Delete</Menu.Item>{/if}
										{#if !comment.mine}<Menu.Item onSelect={() => (reporting = comment.id)}>Report</Menu.Item>{/if}
									</Menu.Content>
								</Menu.Root>
							{/if}
						</div>
					{/if}
				{/if}
				{#if comment.replies.length || replyTo === comment.id}
					<ul class="mt-3 space-y-4 border-l pl-4">
						{#each comment.replies as child (child.id)}{@render item(child, true)}{/each}
						{#if replyTo === comment.id}
							<li><CommentForm label="Your reply" button="Reply" onsend={(body) => post(body, comment.id)} oncancel={() => (replyTo = undefined)} /></li>
						{/if}
					</ul>
				{/if}
			</div>
		</article>
	</li>
{/snippet}

<div class="space-y-6">
	{#if !signedIn}
		<p class="panel p-4"><a class="link" href={signInHref}>Sign in</a> to join the conversation.</p>
	{:else if blocked}
		<p class="panel text-muted-foreground p-4">{blocked}</p>
	{:else}
		<CommentForm label="Add a comment" button="Comment" onsend={(body) => post(body)} />
	{/if}

	{#if comments.length}
		<div class="flex items-center justify-between gap-4">
			<p class="text-muted-foreground num text-sm">{plural(total, 'thread')}</p>
			<label class="flex items-center gap-2 text-sm">Sort by
				<select class="field-input !min-h-9 !w-auto !py-1" bind:value={sort} onchange={() => load(1)}>
					<option value="newest">Newest</option><option value="oldest">Oldest</option><option value="helpful">Most helpful</option>
				</select>
			</label>
		</div>
		<ul class="space-y-6" aria-busy={loading}>
			{#each comments as comment (comment.id)}{@render item(comment, false)}{/each}
		</ul>
		{#if loading}<SkeletonLoader label="Loading comments" />
		{:else if comments.length < total}<Button variant="outline" onclick={() => load(pageNo + 1)}>Show more comments</Button>{/if}
	{:else}
		<EmptyState title="No comments yet" text="Ask a question or tell the team what you think." />
	{/if}
</div>

{#if reporting}<ReportDialog type="comment" id={reporting} bind:open={() => true, (open) => !open && (reporting = undefined)} />{/if}
