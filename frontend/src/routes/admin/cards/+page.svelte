<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PrintableId from '#lib/components/PrintableId.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { ago } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
</script>

<svelte:head><title>Card requests | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Card requests</h1>
	<p class="text-muted-foreground max-w-prose">Download the PDF, print it at 100% on both sides, then mark it as ready so its owner knows. Each card costs ₱100, paid when you hand it over.</p>
	<ListFilter options={[['', 'To print'], ['ready', 'Ready'], ['handed_over', 'Handed over'], ['cancelled', 'Cancelled']]} />
	{#if data.requests.length}
		<ul class="grid gap-4 xl:grid-cols-2">
			{#each data.requests as request (request.id)}
				<li class="panel min-w-0 p-5">
					<div class="mb-5 flex flex-wrap items-center justify-between gap-3">
						<p class="min-w-0"><a class="font-semibold hover:underline" href="/admin/users/{request.person.id}">{request.person.name}</a><span class="text-muted-foreground block text-sm">Requested {ago(request.created_at)}</span></p>
						<div class="flex gap-2">
							{#if request.state === 'requested'}<form method="POST" use:enhance={submit({ success: `${request.person.name} was told that the card is ready.` })}><input type="hidden" name="id" value={request.id} /><input type="hidden" name="state" value="ready" /><Button type="submit" size="sm">Mark as ready</Button></form>
							{:else if request.state === 'ready'}<form method="POST" use:enhance={submit({ success: 'Marked as paid and handed over.' })}><input type="hidden" name="id" value={request.id} /><input type="hidden" name="state" value="handed_over" /><Button type="submit" size="sm">Paid and handed over</Button></form>{/if}
							{#if request.state === 'requested' || request.state === 'ready'}
								<ConfirmForm action="" trigger="Cancel" title="Cancel this request?" text="{request.person.name} can ask for a card again later." confirm="Cancel the request" success="Request cancelled." variant="ghost" danger><input type="hidden" name="id" value={request.id} /><input type="hidden" name="state" value="cancelled" /></ConfirmForm>
							{/if}
						</div>
					</div>
					<PrintableId person={request.person} card={request.card} qr={request.qr} />
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="No card requests here" />{/if}
</div>
