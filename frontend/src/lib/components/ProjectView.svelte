<script lang="ts">
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import type { Snippet } from 'svelte';
	import { date, DEV_STATUS } from '#lib/format.ts';
	import type { ProjectDetail } from '#lib/types.ts';
	import CreatorCard from './CreatorCard.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import ExpandableDescription from './ExpandableDescription.svelte';
	import ImageGallery from './ImageGallery.svelte';
	import RatingStars from './RatingStars.svelte';
	import YouTubeEmbed from './YouTubeEmbed.svelte';

	/** The project page itself, shared by the public page and the private preview so both look the same. */
	type Shown = Pick<
		ProjectDetail,
		'title' | 'short_description' | 'department' | 'additional_departments' | 'description_html' | 'dev_status' | 'project_type' | 'links' | 'tags' | 'images' | 'team' | 'started_on' | 'completed_on' | 'academic_year'
	> & { category: { name: string; slug: string } | null; published_at?: string; updated_at?: string; rating?: number | null; review_count?: number };
	type Props = { project: Shown; draft?: boolean; vote?: Snippet; actions?: Snippet; children?: Snippet };
	let { project, draft = false, vote, actions, children }: Props = $props();

	const links = $derived(
		([
			['Website', project.links.website_url],
			['Source code', project.links.github_url],
			['Documentation', project.links.docs_url],
			['Download', project.links.download_url],
			['More', project.links.other_url]
		] as const).filter(([, url]) => url)
	);
	const details = $derived(
		(
			[
				['Status', DEV_STATUS[project.dev_status]],
				['Type', project.project_type === 'team' ? 'Team' : 'Individual'],
				['Academic year', project.academic_year],
				['Started', project.started_on && date(project.started_on)],
				['Completed', project.completed_on && date(project.completed_on)],
				['Published', project.published_at && date(project.published_at)]
			] as const
		).filter(([, value]) => value)
	);
</script>

<article class="wrap grid gap-x-10 gap-y-8 py-8 lg:grid-cols-[minmax(0,1fr)_20rem]">
	<div class="min-w-0 space-y-10">
		<header>
			<div class="flex flex-wrap items-center gap-2">
				<DepartmentBadge department={project.department} full />
				{#each project.additional_departments as department (department.id)}<DepartmentBadge {department} />{/each}
				{#if project.category}<a href="/discover?category={project.category.slug}" class="text-muted-foreground text-sm hover:underline">{project.category.name}</a>{/if}
			</div>
			<h1 class="mt-3 sm:text-[2rem]">{project.title}</h1>
			<p class="text-muted-foreground mt-2 text-lg">{project.short_description}</p>
			{#if project.review_count}<a href="#reviews" class="mt-2 inline-block text-sm"><RatingStars rating={project.rating} count={project.review_count} /></a>{/if}
			{#if vote}<div class="mt-5 lg:hidden">{@render vote()}</div>{/if}
		</header>
		{#if project.links.youtube_id}<YouTubeEmbed id={project.links.youtube_id} title={project.title} />{/if}
		{#if project.description_html}
			<section aria-labelledby="about"><h2 id="about" class="mb-3">About</h2><ExpandableDescription html={project.description_html} /></section>
		{/if}
		{#if project.images.length}
			<section aria-labelledby="screenshots"><h2 id="screenshots" class="mb-4">Screenshots</h2><ImageGallery images={project.images} title={project.title} {draft} /></section>
		{/if}
		<!-- On phones the facts come before the discussion. -->
		<div class="lg:hidden">{@render facts()}</div>
		{@render children?.()}
	</div>
	<aside class="hidden lg:block" aria-label="Project details">
		<div class="sticky top-20 max-h-[calc(100dvh-6rem)] space-y-6 overflow-y-auto pb-2">
			{@render vote?.()}
			{@render facts()}
		</div>
	</aside>
</article>

{#snippet facts()}
	<div class="space-y-6">
		{#if actions}<div class="space-y-2">{@render actions()}</div>{/if}
		<dl class="title-block grid-cols-2">
			{#each details as [label, value] (label)}<div class="!py-2.5 last:odd:col-span-2"><dt class="text-muted-foreground text-xs">{label}</dt><dd class="text-sm font-semibold">{value}</dd></div>{/each}
		</dl>
		<section aria-label="Made by">
			<h2 class="mb-3 text-base">Made by</h2>
			<ul class="space-y-3">{#each project.team as member (member.person.id)}<li><CreatorCard person={member.person} role={member.role_title} /></li>{/each}</ul>
		</section>
		{#if links.length}
			<section aria-label="Links">
				<h2 class="mb-2 text-base">Links</h2>
				<ul class="space-y-1.5">{#each links as [label, url] (label)}<li><a class="link inline-flex items-center gap-1.5" href={url} target="_blank" rel="noopener nofollow ugc">{label}<ExternalLink class="size-3.5" aria-hidden="true" /><span class="sr-only">(opens in a new tab)</span></a></li>{/each}</ul>
			</section>
		{/if}
		{#if project.tags.length}
			<section aria-label="Tags">
				<h2 class="mb-2 text-base">Tags</h2>
				<ul class="flex flex-wrap gap-1.5">{#each project.tags as tag (tag.slug)}<li><a href="/tags/{tag.slug}" class="bg-muted block rounded-sm px-2 py-1 text-sm hover:underline">{tag.name}</a></li>{/each}</ul>
			</section>
		{/if}
	</div>
{/snippet}
