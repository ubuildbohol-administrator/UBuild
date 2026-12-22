<script lang="ts">
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import Field from '#lib/components/Field.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import RatingStars from '#lib/components/RatingStars.svelte';
	import { ago } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Comments and reviews | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Comments and reviews</h1>
	<ListFilter param="kind" options={[['', 'All'], ['comment', 'Comments'], ['review', 'Reviews']]} />
	{#if data.items.length}
		<ul class="panel divide-y">
			{#each data.items as item (item.id)}
				<li class="flex flex-wrap items-start justify-between gap-3 p-4">
					<div class="min-w-0 flex-1">
						<p class="text-muted-foreground text-sm">{item.author?.name ?? 'Former member'}, {item.kind} on <a class="link" href="/projects/{item.project_slug}#{item.kind}s">{item.project_title}</a>, {ago(item.created_at)}</p>
						{#if item.rating}<div class="mt-1 text-sm"><RatingStars rating={item.rating} /></div>{/if}
						<p class="mt-1 whitespace-pre-line">{item.body}</p>
					</div>
					<ConfirmForm action="?/remove" trigger="Remove" title="Remove this {item.kind}?" text="It disappears from the project. The removal is recorded in the audit log." confirm="Remove" success="Removed." danger>
						<input type="hidden" name="kind" value={item.kind} /><input type="hidden" name="id" value={item.id} />
						<Field id="reason" label="Reason" optional>{#snippet children(c)}<input {...c} name="reason" maxlength="500" class="field-input" />{/snippet}</Field>
					</ConfirmForm>
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="Nothing posted yet" />{/if}
</div>
