<script lang="ts">
	import { enhance } from '$app/forms';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Field from '#lib/components/Field.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { ago } from '#lib/format.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
</script>

<svelte:head><title>Blog | UBuild administration</title></svelte:head>
<div class="space-y-6">
	<h1>Blog</h1>
	<form method="POST" class="panel flex flex-wrap items-end gap-3 p-5" use:enhance={submit({ busy: (b) => (busy = b) })}>
		<Field id="title" label="Title of a new post" error={form?.fields?.title} class="min-w-60 flex-1">{#snippet children(c)}<input {...c} name="title" required maxlength="120" class="field-input" defaultValue={form?.values?.title ?? ''} />{/snippet}</Field>
		<Button type="submit" class="h-11" disabled={busy}>Start draft</Button>
	</form>
	{#if data.posts.length}
		<ul class="panel divide-y overflow-hidden">
			{#each data.posts as post (post.id)}
				<li class="hover:bg-muted/50 relative flex flex-wrap items-center gap-x-3 gap-y-1 px-5 py-4">
					<a href="/admin/blog/{post.id}" class="min-w-0 flex-1 truncate font-semibold after:absolute after:inset-0">{post.title}</a>
					<span class="text-muted-foreground text-sm">Edited {ago(post.updated_at)}</span>
					<StateBadge state={post.published_at ? 'published' : 'draft'} label={post.published_at ? 'Published' : 'Draft'} />
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No posts yet" text="Write the first guide for the students who come next." />{/if}
</div>
