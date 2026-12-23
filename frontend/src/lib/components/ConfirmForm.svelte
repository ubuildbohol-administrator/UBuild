<script lang="ts">
	import { enhance } from '$app/forms';
	import type { Snippet } from 'svelte';
	import { submit } from '#lib/form.ts';
	import DialogIcon from './DialogIcon.svelte';
	import { Button, type ButtonVariant } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	type Props = {
		action: string;
		trigger: string;
		title: string;
		text: string;
		confirm: string;
		success?: string;
		variant?: ButtonVariant;
		danger?: boolean;
		/** Extra fields, such as a reason. */
		children?: Snippet;
	};
	let { action, trigger, title, text, confirm, success, variant = 'outline', danger = false, children }: Props = $props();
	let open = $state(false);
	let busy = $state(false);
</script>

<!-- Asks first, for changes that are hard to take back. -->
<Dialog.Root bind:open>
	<Dialog.Trigger>
		{#snippet child({ props })}<Button {variant} size="sm" {...props}>{trigger}</Button>{/snippet}
	</Dialog.Trigger>
	<Dialog.Content class="rounded-xl sm:max-w-md">
		<Dialog.Header class="sm:text-center">
			<DialogIcon {danger} label={confirm} />
			<Dialog.Title class="text-xl">{title}</Dialog.Title>
			<Dialog.Description>{text}</Dialog.Description>
		</Dialog.Header>
		<form method="POST" {action} class="space-y-4" use:enhance={submit({ success, busy: (b) => (busy = b), done: () => (open = false) })}>
			{@render children?.()}
			<div class="grid grid-cols-2 gap-2">
				<Button size="lg" variant="outline" onclick={() => (open = false)}>Cancel</Button>
				<Button size="lg" type="submit" variant={danger ? 'destructive' : 'default'} disabled={busy}>{confirm}</Button>
			</div>
		</form>
	</Dialog.Content>
</Dialog.Root>
