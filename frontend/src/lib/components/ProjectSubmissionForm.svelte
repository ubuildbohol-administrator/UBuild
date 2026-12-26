<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { goto, refreshAll } from '$app/navigation';
	import { askBeforeLeaving } from '#lib/ask.svelte.ts';
	import { ApiError, messageOf, request } from '#lib/client.ts';
	import { pictures } from '#lib/pictures.ts';
	import { DEV_STATUS } from '#lib/format.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { DraftInput, Me, Meta, ProjectEditor } from '#lib/types.ts';
	import { youtubeId } from '#lib/youtube.ts';
	import Field from './Field.svelte';
	import ImageManager from './ImageManager.svelte';
	import Note from './Note.svelte';
	import PictureEditor from './PictureEditor.svelte';
	import ProjectTile from './ProjectTile.svelte';
	import TagInput from './TagInput.svelte';
	import YouTubeEmbed from './YouTubeEmbed.svelte';
	import { Button } from './ui/button/index.ts';

	let { editor, meta, me }: { editor: ProjectEditor; meta: Meta; me: Me } = $props();

	type Draft = { [K in keyof DraftInput]-?: NonNullable<DraftInput[K]> };
	const fromVersion = (v: ProjectEditor['version']): Draft => ({
		title: v.title,
		short_description: v.short_description,
		description_md: v.description_md,
		primary_department_id: v.primary_department_id,
		category_id: v.category_id ?? '',
		dev_status: v.dev_status ?? '',
		project_type: v.project_type,
		started_on: v.started_on ?? '',
		completed_on: v.completed_on ?? '',
		academic_year: v.academic_year ?? '',
		website_url: v.website_url ?? '',
		github_url: v.github_url ?? '',
		docs_url: v.docs_url ?? '',
		download_url: v.download_url ?? '',
		other_url: v.other_url ?? '',
		youtube_url: v.youtube_id ? `https://youtu.be/${v.youtube_id}` : '',
		tags: v.tags.map((t) => t.name)
	});
	// The page remounts this form for each version, so reading the prop once is right.
	// svelte-ignore state_referenced_locally
	const draft = $state(fromVersion(editor.version));
	// svelte-ignore state_referenced_locally
	let images = $state.raw(editor.version.images);
	// svelte-ignore state_referenced_locally
	let logo = $state(editor.version.logo);
	const department = $derived(meta.departments.find((d) => d.id === draft.primary_department_id) ?? editor.owner.department);
	let saved = $state(JSON.stringify($state.snapshot(draft)));
	const dirty = $derived(JSON.stringify(draft) !== saved);
	let errors = $state<Record<string, string>>({});
	let busy = $state(false);
	let step = $state(0);
	let heading = $state<HTMLElement>();

	const STEPS = [
		{ title: 'Basics', fields: ['title', 'short_description', 'description_md', 'primary_department_id', 'category_id', 'dev_status', 'project_type'] },
		{ title: 'Details and links', fields: ['started_on', 'completed_on', 'academic_year', 'website_url', 'github_url', 'docs_url', 'download_url', 'other_url', 'youtube_url', 'tags'] },
		{ title: 'Pictures', fields: [] },
		{ title: 'Check and submit', fields: [] }
	];
	const LINKS = [
		['website_url', 'Website or live demo'],
		['github_url', 'GitHub repo'],
		['docs_url', 'Documentation'],
		['download_url', 'Download'],
		['other_url', 'Another link']
	] as const;
	const ask = $derived(pictures(meta.categories.find((c) => c.id === draft.category_id)?.slug));
	const video = $derived(youtubeId(draft.youtube_url));
	const missing = $derived(
		[
			!draft.short_description.trim() && 'a short description',
			!draft.description_md.trim() && 'a full description',
			!draft.category_id && 'a category',
			!draft.dev_status && 'a status'
		].filter(Boolean)
	);

	async function save(quiet = false) {
		if (busy) return false;
		if (!dirty) {
			if (!quiet) toast('Everything is saved.');
			return true;
		}
		busy = true;
		const sent = $state.snapshot(draft);
		const nullable = Object.fromEntries(Object.entries(sent).map(([k, v]) => [k, v === '' && !['title', 'short_description', 'description_md'].includes(k) ? null : v]));
		try {
			const { data } = await request<ProjectEditor>('PUT', `/projects/${editor.id}/draft`, nullable);
			saved = JSON.stringify(sent);
			errors = {};
			editor = data;
			if (!quiet) toast('Draft saved.');
			return true;
		} catch (error) {
			errors = error instanceof ApiError ? { ...error.body.fields } as Record<string, string> : {};
			const at = STEPS.findIndex((s) => s.fields.some((f) => errors[f]));
			if (at >= 0) step = at;
			toast(at >= 0 ? 'Check the highlighted fields.' : messageOf(error), 'error');
			return false;
		} finally {
			busy = false;
		}
	}
	async function go(to: number) {
		if (!(await save(true))) return;
		step = to;
		requestAnimationFrame(() => heading?.focus());
	}
	async function send() {
		if (!(await save(true))) return;
		busy = true;
		try {
			// A rejected version reopens on the first save; nothing may have changed since.
			if (editor.version.state === 'rejected') await request('POST', `/projects/${editor.id}/revision`);
			await request('POST', `/projects/${editor.id}/submission`);
			// The main administrator's projects skip the review.
			const { data } = await request<ProjectEditor>('GET', `/projects/${editor.id}/draft`);
			toast(data.version.state === 'approved' ? 'Published. It is online now.' : 'Sent for review. We will notify you.');
			await refreshAll();
			await goto(`/dashboard/projects/${editor.id}`);
		} catch (error) {
			toast(messageOf(error), 'error');
		} finally {
			busy = false;
		}
	}
	askBeforeLeaving(() => dirty && !busy);
</script>

<section class="panel" aria-label="Edit project">
	<ol class="grid grid-cols-4 border-b" aria-label="Steps">
		{#each STEPS as item, i (item.title)}
			<li class="border-l first:border-l-0">
				<button type="button" onclick={() => go(i)} aria-current={i === step ? 'step' : undefined} class="aria-[current]:border-primary aria-[current]:text-foreground text-muted-foreground flex h-full w-full items-center justify-center gap-2 border-b-2 border-transparent px-2 py-3 text-sm font-semibold sm:justify-start sm:px-4">
					<span class="num bg-muted flex size-6 shrink-0 items-center justify-center rounded-sm text-xs">{#if i < step}<Check class="size-3.5" aria-hidden="true" />{:else}{i + 1}{/if}</span><span class="sr-only sm:not-sr-only">{item.title}</span>
				</button>
			</li>
		{/each}
	</ol>

	<form class="space-y-6 p-4 sm:p-6" novalidate onsubmit={(event) => { event.preventDefault(); save(); }}>
		<h2 bind:this={heading} tabindex="-1" class="outline-none">{STEPS[step]?.title}</h2>
		{#if step === 0}
			<Field id="title" label="Title" error={errors.title}>{#snippet children(c)}<input {...c} bind:value={draft.title} maxlength="100" required class="field-input" />{/snippet}</Field>
			<Field id="short_description" label="Short description" hint="One sentence for cards and search results. {160 - draft.short_description.length} characters left." error={errors.short_description}>{#snippet children(c)}<textarea {...c} bind:value={draft.short_description} maxlength="160" rows="2" class="field-input"></textarea>{/snippet}</Field>
			<Field id="description_md" label="Full description" hint="What problem it solves, how it works, what you learned. You can use Markdown: **bold**, ## headings, lists and links." error={errors.description_md}>{#snippet children(c)}<textarea {...c} bind:value={draft.description_md} maxlength="20000" rows="12" class="field-input"></textarea>{/snippet}</Field>
			<div class="grid gap-4 sm:grid-cols-2">
				<Field id="primary_department_id" label="Main department" hint="Your collaborators' departments are added when they join." error={errors.primary_department_id}>{#snippet children(c)}<select {...c} bind:value={draft.primary_department_id} class="field-input">{#each meta.departments as d (d.id)}<option value={d.id}>{d.name}</option>{/each}</select>{/snippet}</Field>
				<Field id="category_id" label="Category" error={errors.category_id}>{#snippet children(c)}<select {...c} bind:value={draft.category_id} class="field-input"><option value="">Choose a category</option>{#each meta.categories as item (item.id)}<option value={item.id}>{item.name}</option>{/each}</select>{/snippet}</Field>
				<Field id="dev_status" label="Status" error={errors.dev_status}>{#snippet children(c)}<select {...c} bind:value={draft.dev_status} class="field-input"><option value="">Choose a status</option>{#each Object.entries(DEV_STATUS) as [value, label] (value)}<option {value}>{label}</option>{/each}</select>{/snippet}</Field>
				<Field id="project_type" label="Type" error={errors.project_type}>{#snippet children(c)}<select {...c} bind:value={draft.project_type} class="field-input"><option value="individual">Individual</option><option value="team">Team</option></select>{/snippet}</Field>
			</div>
		{:else if step === 1}
			<div class="grid gap-4 sm:grid-cols-3">
				<Field id="started_on" label="Started" optional error={errors.started_on}>{#snippet children(c)}<input {...c} type="date" bind:value={draft.started_on} class="field-input" />{/snippet}</Field>
				<Field id="completed_on" label="Completed" optional error={errors.completed_on}>{#snippet children(c)}<input {...c} type="date" bind:value={draft.completed_on} class="field-input" />{/snippet}</Field>
				<Field id="academic_year" label="Academic year" optional error={errors.academic_year}>{#snippet children(c)}<input {...c} bind:value={draft.academic_year} placeholder="2026-2027" maxlength="9" class="field-input" />{/snippet}</Field>
			</div>
			<TagInput bind:tags={draft.tags} error={errors.tags} />
			<div class="grid gap-4 sm:grid-cols-2">
				{#each LINKS as [name, label] (name)}
					<Field id={name} {label} optional error={errors[name]}>{#snippet children(c)}<input {...c} type="url" inputmode="url" bind:value={draft[name]} placeholder="https://" class="field-input" />{/snippet}</Field>
				{/each}
			</div>
			<Field id="youtube_url" label="YouTube video" optional hint="A link to a video, a Short or a youtu.be address." error={errors.youtube_url ?? (draft.youtube_url.trim() && !video ? 'This is not a YouTube video link.' : undefined)}>{#snippet children(c)}<input {...c} type="url" inputmode="url" bind:value={draft.youtube_url} placeholder="https://youtu.be/…" class="field-input" />{/snippet}</Field>
			{#if video}<div class="max-w-md">{#key video}<YouTubeEmbed id={video} title={draft.title} />{/key}</div>{/if}
		{:else if step === 2}
			{#snippet logoEditor()}
				<PictureEditor path="/projects/{editor.id}/logo" what="logo" present={!!logo} hint="A square picture, at least 400 pixels wide. We round the corners for you." onchange={(id) => (logo = id)}>
					<ProjectTile project={{ logo, department }} draft class="size-24" />
				</PictureEditor>
			{/snippet}
			{#if ask.logoFirst}<section class="space-y-3"><h3 class="text-base">Logo <span class="text-muted-foreground font-normal">(optional)</span></h3>{@render logoEditor()}</section>{/if}
			<section class="space-y-3">
				<div><h3 class="text-base">{ask.heading}</h3><p class="text-muted-foreground text-sm">{ask.photos}{ask.logoFirst ? '' : ' The cover image stands for your project everywhere on UBuild.'}</p></div>
				<ImageManager projectId={editor.id} bind:images />
			</section>
			{#if !ask.logoFirst}
				<details open={!!logo}>
					<summary class="text-primary w-fit cursor-pointer text-sm font-semibold">Add a logo (optional)</summary>
					<div class="space-y-3 pt-4"><p class="text-muted-foreground text-sm">Only if your project has its own brand. It then replaces the photo in lists.</p>{@render logoEditor()}</div>
				</details>
			{/if}
		{:else}
			{#if missing.length}<Note tone="warning">Still needed: {missing.join(', ')}.</Note>
			{:else}<p>Everything we need is here. {me.owner ? 'You are the main administrator, so it goes online right away.' : 'A moderator checks each project before it goes public, usually for completeness and appropriate content.'}</p>{/if}
			<ul class="list-disc space-y-1 pl-5">
				{#if logo || ask.logoFirst}<li>{logo ? 'A logo' : images.length ? 'No logo. Your cover image is shown instead.' : 'No logo. Your department icon is shown instead.'}</li>{/if}
				<li>{images.length ? `${images.length} of 5 images` : 'No images. Projects with pictures are easier to understand.'}</li>
				<li>{draft.tags.length ? `Tags: ${draft.tags.join(', ')}` : 'No tags. Tags help people find your project.'}</li>
			</ul>
			{#if me.verification_status !== 'verified'}<Note tone="warning">You can submit once your university affiliation is verified. Your draft is saved.</Note>
			{:else if !editor.is_owner}<p class="text-muted-foreground">Only the project owner can send it for review.</p>{/if}
			<div class="flex flex-wrap gap-2">
				<Button onclick={send} aria-busy={busy} disabled={busy || missing.length > 0 || !editor.is_owner || me.verification_status !== 'verified'}>{me.owner ? 'Publish now' : 'Submit for review'}</Button>
				<Button variant="outline" href="/dashboard/projects/{editor.id}/preview">Preview first</Button>
			</div>
		{/if}
		<div class="flex flex-wrap items-center gap-2 border-t pt-4">
			{#if step > 0}<Button variant="outline" onclick={() => go(step - 1)} disabled={busy}>Back</Button>{/if}
			{#if step < STEPS.length - 1}<Button onclick={() => go(step + 1)} aria-busy={busy} disabled={busy}>Save and continue</Button>{/if}
			<Button type="submit" variant="ghost" disabled={busy || !dirty}>Save draft</Button>
			<span class="text-muted-foreground ml-auto text-sm" role="status">{busy ? 'Saving…' : dirty ? 'Unsaved changes' : 'All changes saved'}</span>
		</div>
	</form>
</section>
