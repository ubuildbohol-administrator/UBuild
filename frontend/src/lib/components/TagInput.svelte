<script lang="ts">
	import X from '@lucide/svelte/icons/x';
	import { request } from '#lib/client.ts';
	import type { Tag } from '#lib/types.ts';
	import Field from './Field.svelte';

	let { tags = $bindable(), error }: { tags: string[]; error?: string } = $props();
	let text = $state('');
	let suggestions = $state<Tag[]>([]);
	let timer: ReturnType<typeof setTimeout>;
	let control: AbortController | undefined;
	const MAX = 8;

	function add(value: string) {
		for (const part of value.split(',')) {
			const name = part.trim().replace(/\s+/g, ' ').slice(0, 40);
			if (name && tags.length < MAX && !tags.some((t) => t.toLowerCase() === name.toLowerCase())) tags = [...tags, name];
		}
		text = '';
		suggestions = [];
	}
	function oninput() {
		// Picking a suggestion fills in its exact name.
		if (text.includes(',') || suggestions.some((s) => s.name === text)) return add(text);
		clearTimeout(timer);
		control?.abort();
		const q = text.trim();
		if (!q) return void (suggestions = []);
		timer = setTimeout(async () => {
			control = new AbortController();
			const found = await request<Tag[]>('GET', `/tags?q=${encodeURIComponent(q)}`, undefined, control.signal).catch(() => null); // suggestions are only a help
			if (found) suggestions = found.data.filter((s) => !tags.some((t) => t.toLowerCase() === s.name.toLowerCase()));
		}, 200);
	}
	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'Enter' && text.trim()) {
			event.preventDefault();
			add(text);
		} else if (event.key === 'Backspace' && !text) tags = tags.slice(0, -1);
	}
</script>

<Field id="tags" label="Tags" optional hint="Up to eight technologies or topics. Press Enter or type a comma after each." {error}>
	{#snippet children(c)}
		<div class="field-input flex flex-wrap items-center gap-1.5 !py-1.5">
			{#each tags as tag, i (tag)}
				<span class="bg-muted inline-flex items-center gap-1 rounded-sm py-0.5 pr-1 pl-2 text-sm">{tag}<button type="button" class="p-0.5" onclick={() => (tags = tags.filter((_, n) => n !== i))}><X class="size-3.5" aria-hidden="true" /><span class="sr-only">Remove {tag}</span></button></span>
			{/each}
			{#if tags.length < MAX}<input {...c} bind:value={text} {oninput} {onkeydown} onblur={() => text.trim() && add(text)} list="tag-suggestions" autocomplete="off" maxlength="60" class="min-w-32 flex-1 bg-transparent py-1 outline-none" />{/if}
		</div>
		<datalist id="tag-suggestions">{#each suggestions as s (s.slug)}<option value={s.name}></option>{/each}</datalist>
	{/snippet}
</Field>
