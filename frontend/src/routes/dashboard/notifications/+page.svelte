<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { enhance } from '$app/forms';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import NotificationItem from '#lib/components/NotificationItem.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
</script>

<svelte:head><title>Notifications | UBuild</title></svelte:head>
<div class="space-y-5">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h1>Notifications</h1>
		<div class="flex gap-2">
			{#if data.me.unread}<form method="POST" use:enhance={submit()}><Button type="submit" variant="outline" size="sm">Mark all as read</Button></form>{/if}
			<Button variant="ghost" size="sm" href="/settings/account#notifications">Preferences</Button>
		</div>
	</div>
	{#if data.items.length}
		<ul class="panel divide-y">
			{#each data.items as item (item.id)}
				<li class="flex items-center">
					<div class="min-w-0 flex-1"><NotificationItem {item} /></div>
					{#if !item.read}<form method="POST" class="pr-2 sm:pr-3" use:enhance={submit()}><input type="hidden" name="id" value={item.id} /><Button type="submit" variant="ghost" size="sm"><Check class="sm:hidden" aria-hidden="true" /><span class="max-sm:sr-only">Mark as read</span></Button></form>{/if}
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="Nothing yet" text="Reviews, invitations and decisions about your projects show up here." />{/if}
</div>
