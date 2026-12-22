<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import ProjectSubmissionForm from '#lib/components/ProjectSubmissionForm.svelte';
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
					['Comments', count(data.summary.stats.comments)],
					['Reviews', count(data.summary.stats.reviews)],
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
				{#if editor.state === 'archived'}
					<form method="POST" action="?/restore" use:enhance={submit({ success: 'Project restored.' })}><Button type="submit" variant="outline" size="sm">Restore</Button></form>
				{:else if editor.published}
					<ConfirmForm action="?/archive" trigger="Archive" title="Archive this project?" text="It disappears from UBuild for everyone except your team. Votes and comments are kept, and you can restore it later." confirm="Archive" success="Project archived." />
				{:else}
					<ConfirmForm action="?/delete" trigger="Delete draft" title="Delete this draft?" text="The draft and its images are deleted for good. This cannot be undone." confirm="Delete draft" success="Draft deleted." danger />
				{/if}
			{:else if mine}
				<ConfirmForm action="?/leave" trigger="Leave project" title="Leave this project?" text="You will no longer be listed as a contributor. The owner can invite you again." confirm="Leave" success="You left the project." danger><input type="hidden" name="member" value={mine.id} /></ConfirmForm>
			{/if}
		</div>
	</header>

	{#if stats.length}
		<section aria-label="Statistics">
			<dl class="title-block grid-cols-3 sm:grid-cols-6">{#each stats as [label, value] (label)}<div><dt class="text-muted-foreground text-sm">{label}</dt><dd class="num text-xl font-bold">{value}</dd></div>{/each}</dl>
			<p class="text-muted-foreground mt-2 text-sm">Views count each device at most once a day, so they are not a number of people.</p>
		</section>
	{/if}

	{#if version.state === 'pending'}
		<div class="panel border-l-warning flex flex-wrap items-center justify-between gap-3 border-l-4 p-4">
			<div><p class="font-semibold">Waiting for review</p><p class="text-muted-foreground text-sm">We will notify you when a moderator has looked at it.{editor.published ? ' The published version stays online until then.' : ''}</p></div>
			{#if editor.is_owner}<form method="POST" action="?/withdraw" use:enhance={submit({ success: 'Submission withdrawn. You can edit again.' })}><Button type="submit" variant="outline" size="sm">Withdraw to edit</Button></form>{/if}
		</div>
	{:else if version.state === 'rejected' && version.rejection_reason}
		<div class="panel border-l-destructive border-l-4 p-4"><p class="font-semibold">Changes requested</p><p class="mt-1 whitespace-pre-line">{version.rejection_reason}</p></div>
	{:else if version.state === 'approved' && editor.can_edit && editor.state === 'published'}
		<div class="panel flex flex-wrap items-center justify-between gap-3 p-4">
			<div><p class="font-semibold">This version is live</p><p class="text-muted-foreground text-sm">Edits go to a new version. It replaces this one after a moderator approves it.</p></div>
			<form method="POST" action="?/revise" use:enhance={submit()}><Button type="submit">Edit project</Button></form>
		</div>
	{/if}

	{#if editable}{#key version.id}<ProjectSubmissionForm {editor} meta={data.meta} me={data.me} />{/key}{/if}
	<TeamManager {editor} />
</div>
