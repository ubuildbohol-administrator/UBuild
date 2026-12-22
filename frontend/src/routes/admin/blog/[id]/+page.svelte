<script lang="ts">
	import { enhance } from '$app/forms';
	import { beforeNavigate, refreshAll } from '$app/navigation';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import Field from '#lib/components/Field.svelte';
	import PictureEditor from '#lib/components/PictureEditor.svelte';
	import PostCover from '#lib/components/PostCover.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	const post = $derived(data.post);
	const values = $derived({ ...post, ...form?.values });
	let busy = $state(false);
	let dirty = $state(false);
	beforeNavigate((navigation) => {
		if (dirty && !busy && (navigation.willUnload || !confirm('Leave without saving your latest changes?'))) navigation.cancel();
	});
</script>

<svelte:head><title>{post.title} | UBuild administration</title></svelte:head>
<div class="max-w-3xl space-y-6">
	<header class="space-y-3">
		<a class="link text-sm" href="/admin/blog">All posts</a>
		<div class="flex flex-wrap items-center gap-3"><h1>{post.title}</h1><StateBadge state={post.published_at ? 'published' : 'draft'} label={post.published_at ? 'Published' : 'Draft'} /></div>
		<div class="flex flex-wrap gap-2">
			{#if post.published_at}<Button variant="outline" size="sm" href="/blog/{post.slug}">View post</Button>{/if}
			<ConfirmForm action="?/delete" trigger="Delete post" title="Delete this post?" text="The post and its picture are deleted for good. This cannot be undone." confirm="Delete post" success="Post deleted." danger />
		</div>
	</header>
	<div class="panel p-5 sm:p-6">
		<PictureEditor path="/admin/posts/{post.id}/cover" what="cover" present={!!post.cover} hint="A wide picture works best. JPEG, PNG or WebP, up to 5 MB." onchange={() => refreshAll()}>
			<PostCover cover={post.cover} draft class="aspect-video w-48 rounded-lg" />
		</PictureEditor>
	</div>
	<form method="POST" action="?/save" class="panel space-y-5 p-5 sm:p-6" oninput={() => (dirty = true)} use:enhance={submit({ busy: (b) => (busy = b), success: 'Post saved.', done: () => (dirty = false) })}>
		<Field id="title" label="Title" error={form?.fields?.title}>{#snippet children(c)}<input {...c} name="title" required maxlength="120" class="field-input" defaultValue={values.title} />{/snippet}</Field>
		<Field id="excerpt" label="Summary" hint="One or two sentences, shown in the list and when the post is shared." error={form?.fields?.excerpt}>{#snippet children(c)}<textarea {...c} name="excerpt" rows="2" maxlength="200" class="field-input" defaultValue={values.excerpt}></textarea>{/snippet}</Field>
		<Field id="body_md" label="Text" hint="You can use Markdown: **bold**, ## headings, lists and links." error={form?.fields?.body_md}>{#snippet children(c)}<textarea {...c} name="body_md" rows="20" maxlength="40000" class="field-input" defaultValue={values.body_md}></textarea>{/snippet}</Field>
		<div class="flex flex-wrap items-center gap-2 border-t pt-5">
			{#if post.published_at}
				<Button type="submit" name="published" value="yes" disabled={busy}>Save changes</Button>
				<Button type="submit" variant="outline" name="published" value="" disabled={busy}>Take offline</Button>
			{:else}
				<Button type="submit" name="published" value="yes" disabled={busy}>Publish</Button>
				<Button type="submit" variant="outline" name="published" value="" disabled={busy}>Save draft</Button>
			{/if}
			<span class="text-muted-foreground ml-auto text-sm" role="status">{busy ? 'Saving…' : dirty ? 'Unsaved changes' : ''}</span>
		</div>
	</form>
</div>
