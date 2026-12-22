<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import Field from '#lib/components/Field.svelte';
	import ProjectView from '#lib/components/ProjectView.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit } from '#lib/form.ts';
	import { fromPreview } from '#lib/preview.ts';

	let { data } = $props();
	const editor = $derived(data.preview.editor);
	const project = $derived(fromPreview(data.preview, data.meta));
</script>

<svelte:head><title>Review: {project.title} | UBuild</title><meta name="robots" content="noindex" /></svelte:head>
<div class="bg-muted border-b">
	<div class="wrap flex flex-wrap items-center justify-between gap-3 py-2.5">
		<p class="text-sm"><a class="link" href="/admin/projects">Back to projects</a> <span class="ml-2">Version {editor.version.version_no}{editor.published ? '. The published version stays online until you approve this one.' : ''}</span></p>
		{#if editor.version.state === 'pending'}
			<div class="flex gap-2">
				<ConfirmForm action="?/reject" trigger="Request changes" title="Request changes" text="Tell the team what to change. They can edit and send it again." confirm="Send back" success="Sent back to the team.">
					<Field id="note" label="What needs to change?">{#snippet children(c)}<textarea {...c} name="note" required rows="4" maxlength="1000" class="field-input"></textarea>{/snippet}</Field>
				</ConfirmForm>
				<form method="POST" action="?/approve" use:enhance={submit({ success: 'Published.' })}><Button type="submit" size="sm">Approve and publish</Button></form>
			</div>
		{:else}<p class="text-sm">This version is not waiting for review.</p>{/if}
	</div>
</div>
<ProjectView {project} draft />
