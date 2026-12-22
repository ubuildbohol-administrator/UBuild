<script lang="ts">
	import { messageOf } from '#lib/client.ts';
	import { Button } from './ui/button/index.ts';

	type Props = { label: string; button: string; initial?: string; onsend: (body: string) => Promise<void>; oncancel?: () => void };
	let { label, button, initial = '', onsend, oncancel }: Props = $props();
	// svelte-ignore state_referenced_locally
	let body = $state(initial);
	let error = $state('');
	let busy = $state(false);
	const id = $props.id();
	const MAX = 2000;

	async function send(event: SubmitEvent) {
		event.preventDefault();
		if (!body.trim() || busy) return;
		busy = true;
		error = '';
		try {
			await onsend(body);
			body = '';
		} catch (cause) {
			error = messageOf(cause);
		} finally {
			busy = false;
		}
	}
</script>

<form onsubmit={send} class="space-y-2">
	<label for={id} class={oncancel ? 'sr-only' : 'block text-sm font-semibold'}>{label}</label>
	<!-- svelte-ignore a11y_autofocus (opened by the person's own click) -->
	<textarea {id} bind:value={body} maxlength={MAX} rows="3" autofocus={!!oncancel} class="field-input" aria-invalid={error ? 'true' : undefined} aria-describedby={error ? `${id}-error` : undefined}></textarea>
	{#if error}<p id="{id}-error" class="text-destructive text-sm font-medium" role="alert">{error}</p>{/if}
	<div class="flex items-center gap-2">
		<Button type="submit" size="sm" aria-busy={busy} disabled={busy || !body.trim()}>{button}</Button>
		{#if oncancel}<Button variant="ghost" size="sm" onclick={oncancel}>Cancel</Button>{/if}
		{#if body.length > MAX - 200}<span class="text-muted-foreground num ml-auto text-sm">{MAX - body.length} left</span>{/if}
	</div>
</form>
