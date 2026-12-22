<script lang="ts">
	import type { Snippet } from 'svelte';
	import { PUBLIC_API_URL } from '$app/env/public';
	import { messageOf, request, upload } from '#lib/client.ts';
	import { imageProblem } from '#lib/images.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import { Button } from './ui/button/index.ts';

	/** Adds, changes or removes one picture that lives at `path` in the API: an avatar, a logo or a cover. */
	type Props = {
		path: string;
		/** What it is called in buttons: "picture", "logo". */
		what: string;
		present: boolean;
		hint?: string;
		/** Gets the picture's new id, or null when it was removed. */
		onchange: (id: string | null) => unknown;
		children: Snippet;
	};
	let { path, what, present, hint = 'JPEG, PNG or WebP, up to 5 MB.', onchange, children }: Props = $props();
	let picker: HTMLInputElement;
	let busy = $state(false);

	async function run(work: () => Promise<{ id: string } | null>, done: string) {
		busy = true;
		try {
			await onchange((await work())?.id ?? null);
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
		run(() => upload(PUBLIC_API_URL, 'PUT', path, file), `The ${what} was updated.`);
	}
	const remove = async () => (await request('DELETE', path)).data;
</script>

<div class="flex flex-wrap items-center gap-4" aria-busy={busy}>
	{@render children()}
	<input bind:this={picker} type="file" accept="image/jpeg,image/png,image/webp" hidden aria-label="Choose a {what}" onchange={(event) => { pick(event.currentTarget.files?.[0]); event.currentTarget.value = ''; }} />
	<div class="space-y-1.5">
		<div class="flex gap-2">
			<Button variant="outline" size="sm" aria-busy={busy} disabled={busy} onclick={() => picker.click()}>{busy ? 'Working…' : `${present ? 'Change' : 'Add'} ${what}`}</Button>
			{#if present}<Button variant="ghost" size="sm" disabled={busy} onclick={() => run(remove, `The ${what} was removed.`)}>Remove</Button>{/if}
		</div>
		<p class="text-muted-foreground text-sm">{hint}</p>
	</div>
</div>
