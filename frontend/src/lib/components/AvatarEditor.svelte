<script lang="ts">
	import { refreshAll } from '$app/navigation';
	import { PUBLIC_API_URL } from '$app/env/public';
	import { messageOf, request, upload } from '#lib/client.ts';
	import { imageProblem } from '#lib/images.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { Person } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import { Button } from './ui/button/index.ts';

	let { person }: { person: Person } = $props();
	let picker: HTMLInputElement;
	let busy = $state(false);

	async function run(work: () => Promise<unknown>, done: string) {
		busy = true;
		try {
			await work();
			await refreshAll();
			toast(done);
		} catch (error) {
			toast(messageOf(error), 'error');
		} finally {
			busy = false;
		}
	}
	function pick(file?: File) {
		if (!file) return;
		const problem = imageProblem(file);
		if (problem) return toast(problem, 'error');
		run(() => upload(PUBLIC_API_URL, 'PUT', '/me/avatar', file), 'Picture updated.');
	}
</script>

<div class="flex items-center gap-4">
	<Avatar {person} class="size-20 text-xl" />
	<input bind:this={picker} type="file" accept="image/jpeg,image/png,image/webp" hidden aria-label="Choose a profile picture" onchange={(event) => { pick(event.currentTarget.files?.[0]); event.currentTarget.value = ''; }} />
	<div class="space-y-1.5">
		<div class="flex gap-2">
			<Button variant="outline" size="sm" disabled={busy} onclick={() => picker.click()}>{person.avatar ? 'Change picture' : 'Add picture'}</Button>
			{#if person.avatar}<Button variant="ghost" size="sm" disabled={busy} onclick={() => run(() => request('DELETE', '/me/avatar'), 'Picture removed.')}>Remove</Button>{/if}
		</div>
		<p class="text-muted-foreground text-sm">JPEG, PNG or WebP, up to 5 MB.</p>
	</div>
</div>
