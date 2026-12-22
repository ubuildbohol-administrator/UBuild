<script lang="ts">
	import ProjectView from '#lib/components/ProjectView.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { fromPreview } from '#lib/preview.ts';

	let { data } = $props();
	const project = $derived(fromPreview(data.preview, data.meta));
</script>

<svelte:head><title>Preview: {project.title} | UBuild</title><meta name="robots" content="noindex" /></svelte:head>
<div class="bg-muted border-b"><div class="wrap flex flex-wrap items-center justify-between gap-3 py-2.5 text-sm"><p><strong>Preview.</strong> Only your team and moderators can see this page.</p><Button variant="outline" size="sm" href="/dashboard/projects/{data.preview.editor.id}">Back to editing</Button></div></div>
<ProjectView {project} draft />
