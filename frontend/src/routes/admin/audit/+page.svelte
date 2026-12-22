<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { dateTime } from '#lib/format.ts';
	import type { AuditEntry } from '#lib/types.ts';

	let { data } = $props();
	const words = (action: string) => {
		const text = action.replace(/[._]/g, ' ');
		return text[0]?.toUpperCase() + text.slice(1);
	};
	const details = (entry: AuditEntry) =>
		Object.entries(entry.meta as Record<string, unknown>)
			.filter(([, v]) => v !== null && v !== '')
			.map(([k, v]) => `${k.replaceAll('_', ' ')}: ${v}`)
			.join(', ');
</script>

<svelte:head><title>Audit log | UBuild</title></svelte:head>
<div class="space-y-5">
	<div><h1>Audit log</h1><p class="text-muted-foreground mt-1">Who did what, and when. Nobody can edit these entries here.</p></div>
	<ListFilter param="kind" options={[['', 'Everything'], ['user', 'Users'], ['identity', 'Private details'], ['project', 'Projects'], ['comment', 'Comments'], ['review', 'Reviews'], ['report', 'Reports'], ['account', 'Deletions']]} />
	{#if data.entries.length}
		<div class="table-wrap" tabindex="0" role="region" aria-label="Audit log">
			<table class="data-table">
				<thead><tr><th scope="col">When</th><th scope="col">Who</th><th scope="col">Action</th><th scope="col">Details</th></tr></thead>
				<tbody>
					{#each data.entries as entry (entry.id)}
						<tr>
							<td class="num whitespace-nowrap">{dateTime(entry.created_at)}</td>
							<td>{entry.actor?.name ?? 'System'}</td>
							<td>{#if entry.target_type === 'user' && entry.target_id && !entry.action.startsWith('account.deleted')}<a class="link" href="/admin/users/{entry.target_id}">{words(entry.action)}</a>{:else}{words(entry.action)}{/if}</td>
							<td class="text-muted-foreground text-sm">{details(entry)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No entries" />{/if}
</div>
