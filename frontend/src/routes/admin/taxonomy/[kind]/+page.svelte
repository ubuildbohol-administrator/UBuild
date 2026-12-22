<script lang="ts">
	import DepartmentIcon from '#lib/components/DepartmentIcon.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import TaxonomyDialog from '#lib/components/TaxonomyDialog.svelte';
	import { count } from '#lib/format.ts';

	let { data } = $props();
	const noun = $derived({ departments: 'department', categories: 'category', tags: 'tag' }[data.kind] ?? 'item');
</script>

<svelte:head><title>{data.title} | UBuild administration</title></svelte:head>
<div class="space-y-5">
	<div class="flex flex-wrap items-center justify-between gap-3"><h1>{data.title}</h1><TaxonomyDialog kind={data.kind} {noun} /></div>
	<ListFilter options={[]} search="Search by name" />
	{#if data.items.length}
		<div class="table-wrap" tabindex="0" role="region" aria-label={data.title}>
			<table class="data-table">
				<thead><tr><th scope="col">Name</th><th scope="col">Projects</th><th scope="col">State</th><th scope="col">Actions</th></tr></thead>
				<tbody>
					{#each data.items as item (item.id)}
						<tr>
							<td><span class="flex items-center gap-2 font-semibold">{#if item.color}<span class="size-3 rounded-sm" style:background={item.color}></span><DepartmentIcon name={item.icon ?? ''} />{/if}{item.name}{#if item.abbr}<span class="text-muted-foreground font-normal">{item.abbr}</span>{/if}</span></td>
							<td class="num">{count(item.uses)}</td>
							<td><StateBadge state={item.is_active ? 'approved' : ''} label={item.is_active ? 'Active' : 'Hidden'} /></td>
							<td><TaxonomyDialog kind={data.kind} {item} {noun} /></td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="Nothing found" />{/if}
</div>
