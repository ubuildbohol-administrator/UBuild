<script lang="ts">
	import { ago, count, PROJECT_STATE, plural } from '#lib/format.ts';
	import type { MyProject } from '#lib/types.ts';
	import StateBadge from './StateBadge.svelte';

	let { project }: { project: MyProject } = $props();
	/** A published project can have a newer version on its way. */
	const working = $derived(project.state === 'published' && project.working_state ? { draft: 'Unpublished changes', pending: 'Update in review', rejected: 'Update rejected' }[project.working_state] : undefined);
	const reason = $derived(project.state === 'rejected' || project.working_state === 'rejected' ? project.rejection_reason : null);
</script>

<li class="hover:bg-muted/50 relative px-4 py-3.5">
	<div class="flex flex-wrap items-center gap-x-3 gap-y-1">
		<a href="/dashboard/projects/{project.id}" class="min-w-0 truncate font-semibold after:absolute after:inset-0">{project.title}</a>
		<StateBadge state={project.state} label={PROJECT_STATE[project.state] ?? project.state} />
		{#if working}<StateBadge state={project.working_state ?? ''} label={working} />{/if}
	</div>
	<p class="text-muted-foreground num mt-1 text-sm">
		{project.is_owner ? 'Owner' : project.role_title}, updated {ago(project.updated_at)}{#if project.published_at}. {plural(project.stats.views, 'view')}, {plural(project.stats.votes, 'vote')} ({count(project.stats.week_votes)} this week), {plural(project.stats.comments, 'comment')}{/if}
	</p>
	{#if reason}<p class="border-destructive mt-2 border-l-2 pl-3 text-sm"><strong>Requested changes:</strong> {reason}</p>{/if}
</li>
