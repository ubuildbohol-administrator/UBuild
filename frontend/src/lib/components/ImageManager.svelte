<script lang="ts">
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import ImagePlus from '@lucide/svelte/icons/image-plus';
	import { ask } from '#lib/ask.svelte.ts';
	import { PUBLIC_API_URL } from '$app/env/public';
	import { messageOf, request, upload } from '#lib/client.ts';
	import { imageProblem, MAX_IMAGES } from '#lib/images.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { Image } from '#lib/types.ts';
	import Field from './Field.svelte';
	import ProjectImage from './ProjectImage.svelte';
	import { Button } from './ui/button/index.ts';

	let { projectId, images = $bindable() }: { projectId: string; images: Image[] } = $props();
	let uploading = $state<{ name: string; url: string }[]>([]);
	let picker: HTMLInputElement;
	let over = $state(false);
	let dragged = $state<number>();
	let replacing: string | undefined;
	const base = $derived(`/projects/${projectId}/images`);

	async function pick(files: Iterable<File>) {
		const target = replacing;
		replacing = undefined;
		for (const file of files) {
			const problem = imageProblem(file) ?? (!target && images.length >= MAX_IMAGES ? `A project can have at most ${MAX_IMAGES} images.` : null);
			if (problem) {
				toast(`${file.name}: ${problem}`, 'error');
				continue;
			}
			const preview = { name: file.name, url: URL.createObjectURL(file) };
			uploading.push(preview);
			try {
				// One after the other: phones on slow connections finish some instead of none.
				if (target) {
					const image = await upload<Image>(PUBLIC_API_URL, 'PUT', `${base}/${target}/file`, file);
					images = images.map((i) => (i.id === target ? image : i));
				} else images = [...images, await upload<Image>(PUBLIC_API_URL, 'POST', base, file)];
			} catch (error) {
				toast(`${file.name}: ${messageOf(error)}`, 'error');
			} finally {
				URL.revokeObjectURL(preview.url);
				uploading = uploading.filter((u) => u.url !== preview.url);
			}
			if (target) break;
		}
	}
	/** Saves order, cover, captions and descriptions together. */
	async function save(next: Image[]) {
		const before = images;
		images = next;
		try {
			await request('PUT', base, next.map(({ id, caption, alt_text, is_cover }) => ({ id, caption: caption || null, alt_text: alt_text || null, is_cover })));
		} catch (error) {
			images = before;
			toast(messageOf(error), 'error');
		}
	}
	function move(from: number, to: number) {
		if (from === to || to < 0 || to >= images.length) return;
		const next = [...images];
		next.splice(to, 0, ...next.splice(from, 1));
		save(next);
	}
	const change = (id: string, patch: Partial<Image>) => save(images.map((i) => (i.id === id ? { ...i, ...patch } : i)));
	async function remove(image: Image) {
		if (!(await ask({ title: 'Delete this image?', text: 'This cannot be undone.', confirm: 'Delete', danger: true }))) return;
		try {
			await request('DELETE', `${base}/${image.id}`);
			const rest = images.filter((i) => i.id !== image.id);
			if (image.is_cover && rest[0]) await save(rest.map((i, n) => ({ ...i, is_cover: n === 0 })));
			else images = rest;
		} catch (error) {
			toast(messageOf(error), 'error');
		}
	}
</script>

<div class="space-y-4">
	{#if images.length + uploading.length < MAX_IMAGES}
		<div
			role="group"
			aria-label="Add images"
			class="flex flex-col items-center gap-3 rounded-lg border-2 border-dashed px-4 py-8 text-center {over ? 'border-primary bg-muted' : ''}"
			ondragover={(event) => { if (dragged === undefined) { event.preventDefault(); over = true; } }}
			ondragleave={() => (over = false)}
			ondrop={(event) => { event.preventDefault(); over = false; if (event.dataTransfer?.files.length) pick(event.dataTransfer.files); }}
		>
			<ImagePlus class="text-muted-foreground size-8" aria-hidden="true" />
			<p>Drop images here, or <Button variant="outline" size="sm" class="mx-1" onclick={() => picker.click()}>Choose files</Button></p>
			<p class="text-muted-foreground text-sm">JPEG, PNG or WebP, up to 5 MB each. {MAX_IMAGES - images.length} of {MAX_IMAGES} left.</p>
		</div>
	{/if}
	<input bind:this={picker} type="file" accept="image/jpeg,image/png,image/webp" multiple hidden aria-label="Choose images" onchange={(event) => { pick([...(event.currentTarget.files ?? [])]); event.currentTarget.value = ''; }} />

	<ol class="space-y-3">
		{#each images as image, i (image.id)}
			<li
				class="bg-background grid gap-4 rounded-lg border p-3 sm:grid-cols-[12rem_minmax(0,1fr)] {dragged === i ? 'opacity-50' : ''}"
				ondragover={(event) => dragged !== undefined && event.preventDefault()}
				ondrop={(event) => { event.preventDefault(); if (dragged !== undefined) move(dragged, i); dragged = undefined; }}
			>
				<div draggable="true" role="presentation" ondragstart={() => (dragged = i)} ondragend={() => (dragged = undefined)} class="cursor-grab">
					<ProjectImage {image} alt={image.alt_text ?? `Image ${i + 1}`} draft variant="thumb" class="aspect-[4/3] w-full rounded-md object-cover" />
				</div>
				<div class="space-y-3">
					<div class="grid gap-3 sm:grid-cols-2">
						<Field id="alt-{image.id}" label="Description for blind visitors">{#snippet children(c)}<input {...c} value={image.alt_text ?? ''} maxlength="200" placeholder="What the picture shows" class="field-input" onchange={(e) => change(image.id, { alt_text: e.currentTarget.value })} />{/snippet}</Field>
						<Field id="caption-{image.id}" label="Caption" optional>{#snippet children(c)}<input {...c} value={image.caption ?? ''} maxlength="200" class="field-input" onchange={(e) => change(image.id, { caption: e.currentTarget.value })} />{/snippet}</Field>
					</div>
					<div class="flex flex-wrap items-center gap-1.5">
						<label class="mr-2 flex items-center gap-2 text-sm"><input type="radio" name="cover" checked={image.is_cover} onchange={() => save(images.map((x) => ({ ...x, is_cover: x.id === image.id })))} class="accent-primary size-4" />Cover image</label>
						<Button variant="ghost" size="icon-sm" disabled={i === 0} onclick={() => move(i, i - 1)}><ArrowUp aria-hidden="true" /><span class="sr-only">Move image {i + 1} up</span></Button>
						<Button variant="ghost" size="icon-sm" disabled={i === images.length - 1} onclick={() => move(i, i + 1)}><ArrowDown aria-hidden="true" /><span class="sr-only">Move image {i + 1} down</span></Button>
						<Button variant="ghost" size="sm" onclick={() => { replacing = image.id; picker.click(); }}>Replace</Button>
						<Button variant="ghost" size="sm" class="text-destructive" onclick={() => remove(image)}>Delete</Button>
					</div>
				</div>
			</li>
		{/each}
		{#each uploading as item (item.url)}
			<li class="flex items-center gap-4 rounded-lg border p-3" role="status"><img src={item.url} alt="" class="h-16 w-24 animate-pulse rounded-md object-cover" /><span class="truncate">Uploading {item.name}…</span></li>
		{/each}
	</ol>
</div>
