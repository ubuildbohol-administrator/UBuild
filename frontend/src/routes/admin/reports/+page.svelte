<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Field from '#lib/components/Field.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { ago, REPORT_REASONS } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
</script>

<svelte:head><title>Reports | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Reports</h1>
	<ListFilter options={[['', 'Open'], ['resolved', 'Resolved'], ['dismissed', 'Dismissed']]} />
	{#if data.reports.length}
		<ul class="space-y-3">
			{#each data.reports as report (report.id)}
				<li class="panel space-y-3 p-4">
					<div>
						<p class="font-semibold">{REPORT_REASONS[report.reason] ?? report.reason}</p>
						<p class="text-muted-foreground text-sm">{report.target_type} by {report.author?.name ?? 'a former member'}{#if report.project_title}, on {#if report.project_slug}<a class="link" href="/projects/{report.project_slug}">{report.project_title}</a>{:else}{report.project_title}{/if}{/if}. Reported by {report.reporter?.name ?? 'a former member'} {ago(report.created_at)}.</p>
					</div>
					{#if report.excerpt}<blockquote class="border-l-2 pl-3 whitespace-pre-line">{report.excerpt}</blockquote>{:else}<p class="text-muted-foreground italic">The content no longer exists.</p>{/if}
					{#if report.details}<p class="text-sm"><strong>Details:</strong> {report.details}</p>{/if}
					{#if report.status === 'open'}
						<div class="flex flex-wrap gap-2">
							<ConfirmForm action="?/remove" trigger={report.target_type === 'project' ? 'Make project private' : 'Remove content'} title="Take this down?" text={report.target_type === 'project' ? 'The project becomes private and only the UBuild team can make it public again.' : 'It disappears from the project, and the report is closed.'} confirm="Take down" success="Taken down." danger>
								<input type="hidden" name="id" value={report.id} /><input type="hidden" name="kind" value={report.target_type} /><input type="hidden" name="target" value={report.target_id} />
								<Field id="note" label="Note for the team" optional>{#snippet children(c)}<input {...c} name="note" maxlength="500" class="field-input" />{/snippet}</Field>
							</ConfirmForm>
							<form method="POST" action="?/close" use:enhance={submit({ success: 'Report dismissed.' })}><input type="hidden" name="id" value={report.id} /><input type="hidden" name="status" value="dismissed" /><Button type="submit" variant="ghost" size="sm">Dismiss, nothing is wrong</Button></form>
						</div>
					{/if}
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No reports here" />{/if}
</div>
