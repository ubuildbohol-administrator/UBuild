<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import ProjectSubmissionForm from '#lib/components/ProjectSubmissionForm.svelte';
	import Note from '#lib/components/Note.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import TeamManager from '#lib/components/TeamManager.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { count, PROJECT_STATE } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
	const editor = $derived(data.editor);
	const version = $derived(editor.version);
	const editable = $derived(editor.can_edit && editor.state !== 'archived' && ['draft', 'rejected'].includes(version.state));
	const mine = $derived(editor.members.find((m) => m.person.id === data.me.person.id));
	const stats = $derived(
		data.summary?.published_at
			? ([
					['Views', count(data.summary.stats.views)],
					['Votes', count(data.summary.stats.votes)],
					['This week', count(data.summary.stats.week_votes)],
					['Ratings', count(data.summary.stats.reviews)],
					['Rating', data.summary.stats.rating?.toFixed(1) ?? 'None']
				] as const)
			: []
	);
</script>

<svelte:head><title>{version.title} | UBuild</title></svelte:head>
<div class="space-y-6">
	<header class="space-y-3">
		<a class="link text-sm" href="/dashboard/projects">My projects</a>
		<div class="flex flex-wrap items-center gap-3"><h1>{version.title}</h1><StateBadge state={editor.state} label={PROJECT_STATE[editor.state] ?? editor.state} /></div>
		<div class="flex flex-wrap gap-2">
			<Button variant="outline" size="sm" href="/dashboard/projects/{editor.id}/preview">Preview</Button>
			{#if editor.state === 'published'}<Button variant="outline" size="sm" href="/projects/{editor.slug}">View public page</Button>{/if}
			{#if editor.is_owner}
				{#if !editor.published}
					<ConfirmForm action="?/delete" trigger="Delete draft" title="Delete this draft?" text="The draft and its images are deleted for good. This cannot be undone." confirm="Delete draft" success="Draft deleted." danger />
				{/if}
			{:else if mine}
				<ConfirmForm action="?/leave" trigger="Leave project" title="Leave this project?" text="You will no longer be listed as a contributor. The owner can invite you again." confirm="Leave" success="You left the project." danger><input type="hidden" name="member" value={mine.id} /></ConfirmForm>
			{/if}
		</div>
	</header>

	<!-- "archived" is the stored name of a published project that was made private. -->
	<section aria-labelledby="visibility" class="panel flex flex-wrap items-center justify-between gap-3 p-4">
		<div class="min-w-0">
			<h2 id="visibility" class="text-base">Visibility: {editor.state === 'published' ? 'Public' : 'Private'}</h2>
			<p class="text-muted-foreground text-sm">
				{#if editor.state === 'published'}Everyone can find and open this project.
				{:else if editor.state === 'archived'}Only your team and moderators can see it. Votes and reviews are kept. Make it public to edit it.
				{:else}Only your team and moderators can see it until it is published. After that, the owner can switch between public and private.{/if}
			</p>
		</div>
		{#if editor.is_owner && editor.state === 'published'}
			<ConfirmForm action="?/archive" trigger="Make private" title="Make this project private?" text="Only your team and moderators will see it. Votes and reviews are kept, and you can make it public again. An update waiting for review goes back to a draft, and a running Spotlight feature ends." confirm="Make private" success="Your project is private." />
		{:else if editor.is_owner && editor.state === 'archived'}
			<form method="POST" action="?/restore" use:enhance={submit({ success: 'Your project is public.' })}><Button type="submit" size="sm">Make public</Button></form>
		{/if}
	</section>

	{#if stats.length}
		<section aria-label="Statistics">
			<dl class="blocks grid-cols-3 sm:grid-cols-5">{#each stats as [label, value] (label)}<div><dt class="text-muted-foreground text-sm">{label}</dt><dd class="num text-xl font-bold">{value}</dd></div>{/each}</dl>
			<p class="text-muted-foreground mt-2 text-sm">Views count each device at most once a day, so they are not a number of people.</p>
		</section>
	{/if}

	{#if version.state === 'pending'}
		<div class="panel flex flex-wrap items-center justify-between gap-3 p-4">
			<div><p class="font-semibold">Waiting for review</p><p class="text-muted-foreground text-sm">We will notify you when a moderator has looked at it.{editor.published ? ' The published version stays online until then.' : ''}</p></div>
			{#if editor.is_owner}<form method="POST" action="?/withdraw" use:enhance={submit({ success: 'Submission withdrawn. You can edit again.' })}><Button type="submit" variant="outline" size="sm">Withdraw to edit</Button></form>{/if}
		</div>
	{:else if version.state === 'rejected' && version.rejection_reason}
		<Note tone="error"><p class="font-semibold">Changes requested</p><p class="mt-1 whitespace-pre-line">{version.rejection_reason}</p></Note>
	{:else if version.state === 'approved' && editor.can_edit && editor.state === 'published'}
		<div class="panel flex flex-wrap items-center justify-between gap-3 p-4">
			<div><p class="font-semibold">This version is live</p><p class="text-muted-foreground text-sm">Edits go to a new version. {data.me.owner ? 'It replaces this one when you publish it.' : 'It replaces this one after a moderator approves it.'}</p></div>
			<form method="POST" action="?/revise" use:enhance={submit()}><Button type="submit">Edit project</Button></form>
		</div>
	{/if}

	{#if editable}{#key version.id}<ProjectSubmissionForm {editor} meta={data.meta} me={data.me} />{/key}{/if}
	<TeamManager {editor} />
</div>
