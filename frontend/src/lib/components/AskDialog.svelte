<script lang="ts">
	import { asking, reply } from '#lib/ask.svelte.ts';
	import DialogIcon from './DialogIcon.svelte';
	import { Button } from './ui/button/index.ts';
	import * as Dialog from './ui/dialog/index.ts';

	const question = $derived(asking.question);
</script>

<Dialog.Root bind:open={() => asking.open, (open) => !open && reply(false)}>
	{#if question}
		<Dialog.Content class="rounded-xl sm:max-w-sm" showCloseButton={false}>
			<Dialog.Header class="sm:text-center">
				<DialogIcon danger={question.danger} label={question.confirm} />
				<Dialog.Title class="text-xl">{question.title}</Dialog.Title>
				<Dialog.Description class="text-base">{question.text}</Dialog.Description>
			</Dialog.Header>
			<div class="mt-2 grid grid-cols-2 gap-2">
				<Button size="lg" variant="outline" onclick={() => reply(false)}>{question.cancel ?? 'Cancel'}</Button>
				<Button size="lg" variant={question.danger ? 'destructive' : 'default'} onclick={() => reply(true)}>{question.confirm}</Button>
			</div>
		</Dialog.Content>
	{/if}
</Dialog.Root>
