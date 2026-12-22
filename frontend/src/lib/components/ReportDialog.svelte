<script lang="ts">
	import { messageOf, request } from '#lib/client.ts';
	import { REPORT_REASONS } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import { Button } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	let { type, id, open = $bindable(false) }: { type: 'project' | 'comment' | 'review'; id: string; open?: boolean } = $props();
	let reason = $state('');
	let details = $state('');
	let busy = $state(false);

	async function send(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		try {
			await request('POST', '/reports', { target_type: type, target_id: id, reason, details: details || null });
			toast('Thank you. A moderator will look at this.');
			open = false;
		} catch (error) {
			toast(messageOf(error), 'error');
		} finally {
			busy = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Report this {type}</Dialog.Title>
			<Dialog.Description>Reports are private. The author is not told who sent them.</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={send} class="space-y-4">
			<fieldset class="space-y-2">
				<legend class="mb-2 text-sm font-semibold">What is wrong?</legend>
				{#each Object.entries(REPORT_REASONS) as [value, label] (value)}
					<label class="flex items-center gap-2"><input type="radio" name="reason" {value} bind:group={reason} required class="accent-primary size-4" />{label}</label>
				{/each}
			</fieldset>
			<div class="space-y-1.5">
				<label for="report-details" class="text-sm font-semibold">Details <span class="text-muted-foreground ml-1 font-normal">(optional)</span></label>
				<textarea id="report-details" bind:value={details} maxlength="1000" rows="3" class="field-input"></textarea>
			</div>
			<Dialog.Footer>
				<Button variant="outline" onclick={() => (open = false)}>Cancel</Button>
				<Button type="submit" aria-busy={busy} disabled={busy}>Send report</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
