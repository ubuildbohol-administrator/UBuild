<script lang="ts">
	import EmptyState from '#lib/components/EmptyState.svelte';
	import { ago } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Review | UBuild administration</title></svelte:head>
<div class="space-y-4">
	<h1>Waiting for review</h1>
	{#if data.queue.length}
		<ul class="panel divide-y overflow-hidden">
			{#each data.queue as item (item.project_id)}
				<li class="hover:bg-muted/50 relative px-4 py-3">
					<a class="font-semibold after:absolute after:inset-0" href="/admin/projects/{item.project_id}">{item.title}</a>{#if item.is_update}<span class="text-muted-foreground ml-2 text-sm">Update of a published project</span>{/if}
					<p class="text-muted-foreground text-sm">{item.owner.name}, {item.owner.department.abbr}, sent {ago(item.submitted_at)}</p>
					<p class="line-clamp-1 text-sm">{item.short_description}</p>
				</li>
			{/each}
		</ul>
	{:else}<EmptyState title="All caught up" text="New submissions show up here, oldest first." />{/if}
</div>
