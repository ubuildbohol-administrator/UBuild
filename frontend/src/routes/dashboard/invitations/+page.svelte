<script lang="ts">
	import { enhance } from '$app/forms';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { ago } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
</script>

<svelte:head><title>Invitations | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Invitations</h1>
	{#if data.invitations.length}
		<ul class="panel divide-y">
			{#each data.invitations as item (item.id)}
				<li class="flex flex-wrap items-center justify-between gap-3 p-4">
					<div>
						<p><strong>{item.invited_by?.name ?? 'A former member'}</strong> invited you to <strong>{item.title}</strong> as {item.role_title}</p>
						<p class="text-muted-foreground text-sm">{ago(item.created_at)}. {item.can_edit ? 'You will be able to edit the project.' : 'You will be listed as a contributor.'} If you voted for it, that vote is withdrawn when you accept.</p>
					</div>
					<form method="POST" class="flex gap-2" use:enhance={submit()}>
						<input type="hidden" name="id" value={item.id} />
						<Button type="submit" name="accept" value="yes" size="sm">Accept</Button>
						<Button type="submit" name="accept" value="no" size="sm" variant="outline">Decline</Button>
					</form>
				</li>
			{/each}
		</ul>
	{:else}<EmptyState title="No open invitations" text="When someone adds you to their project, you can accept or decline here." />{/if}
</div>
