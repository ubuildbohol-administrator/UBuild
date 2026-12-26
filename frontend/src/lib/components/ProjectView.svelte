<script lang="ts">
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import type { Snippet } from 'svelte';
	import { date, DEV_STATUS } from '#lib/format.ts';
	import type { Language, ProjectDetail } from '#lib/types.ts';
	import { pictures } from '#lib/pictures.ts';
	import Avatar from './Avatar.svelte';
	import Collab from './Collab.svelte';
	import CreatorCard from './CreatorCard.svelte';
	import DepartmentBadge from './DepartmentBadge.svelte';
	import ExpandableDescription from './ExpandableDescription.svelte';
	import ImageGallery from './ImageGallery.svelte';
	import LanguageBar from './LanguageBar.svelte';
	import PersonName from './PersonName.svelte';
	import ProjectTile from './ProjectTile.svelte';
	import YouTubeEmbed from './YouTubeEmbed.svelte';

	/** The project page itself, shared by the public page and the private preview so both look the same. */
	type Shown = Pick<
		ProjectDetail,
		'title' | 'logo' | 'short_description' | 'department' | 'additional_departments' | 'description_html' | 'dev_status' | 'project_type' | 'links' | 'tags' | 'images' | 'team' | 'started_on' | 'completed_on' | 'academic_year'
	> & { category: { name: string; slug: string } | null; published_at?: string; updated_at?: string };
	type Props = { project: Shown; draft?: boolean; languages?: Language[]; vote?: Snippet; actions?: Snippet; children?: Snippet };
	let { project, draft = false, languages = [], vote, actions, children }: Props = $props();

	const links = $derived(
		([
			['Website', project.links.website_url],
			['GitHub repo', project.links.github_url],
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

<article class="wrap grid gap-6 py-8 lg:grid-cols-[minmax(0,1fr)_21rem]">
	<div class="min-w-0 space-y-6">
		<header class="pb-2">
			<div class="flex flex-wrap items-center gap-2">
				<DepartmentBadge department={project.department} full />
				{#each project.additional_departments as department (department.id)}<DepartmentBadge {department} />{/each}
				{#if project.category}<a href="/discover?category={project.category.slug}" class="text-muted-foreground text-sm hover:underline">{project.category.name}</a>{/if}
			</div>
			<div class="mt-5 flex items-start gap-4 sm:gap-6">
				<!-- The margin lines the logo up with the top of the title's letters, not of its line. -->
				{#if project.logo}<ProjectTile {project} {draft} class="mt-1.5 size-20 sm:size-28" />{/if}
				<div class="min-w-0"><h1 class="text-3xl sm:text-4xl">{project.title}</h1><p class="text-muted-foreground mt-2 text-lg">{project.short_description}</p></div>
			</div>
			{#if project.team[0] && project.team.length > 1}
				<div class="mt-6 flex items-center gap-3"><Avatar person={project.team[0].person} class="size-9 text-xs" /><PersonName person={project.team[0].person} class="font-semibold" /><Collab team={project.team} title={project.title} /></div>
			{/if}
			{#if vote}<div class="mt-5 lg:hidden">{@render vote()}</div>{/if}
		</header>
		{#if project.links.youtube_id}<YouTubeEmbed id={project.links.youtube_id} title={project.title} />{/if}
		{#if project.description_html}
			<section aria-labelledby="about" class="sharpen panel p-5 sm:p-7"><h2 id="about" class="mb-3">About</h2><ExpandableDescription html={project.description_html} /></section>
		{/if}
		{#if project.images.length}
			<section aria-labelledby="screenshots" class="sharpen panel p-5 sm:p-7"><h2 id="screenshots" class="mb-4">{pictures(project.category?.slug).heading}</h2><ImageGallery images={project.images} title={project.title} {draft} /></section>
		{/if}
		<!-- On phones the facts come before the discussion. -->
		<div class="lg:hidden">{@render facts()}</div>
		{@render children?.()}
	</div>
	<aside class="hidden lg:block" aria-label="Project details">
		<div class="space-y-4">
			{@render vote?.()}
			{@render facts()}
		</div>
	</aside>
</article>

{#snippet facts()}
	<div class="space-y-4">
		{#if actions}<div class="space-y-2">{@render actions()}</div>{/if}
		<dl class="panel space-y-3 p-5 text-sm">
			{#each details as [label, value] (label)}<div class="flex justify-between gap-4"><dt class="text-muted-foreground">{label}</dt><dd class="text-right font-semibold">{value}</dd></div>{/each}
		</dl>
		<section aria-label="Made by" class="panel p-5">
			<!-- Room for the frames of the season, which reach past the pictures. -->
			<h2 class="mb-7 text-base">Made by</h2>
			<ul class="mb-2 space-y-10">{#each project.team as member (member.person.id)}<li><CreatorCard person={member.person} role={member.role_title} /></li>{/each}</ul>
		</section>
		{#if links.length}
			<section aria-label="Links" class="panel p-5">
				<h2 class="mb-2 text-base">Links</h2>
				<ul class="space-y-1.5">{#each links as [label, url] (label)}<li><a class="link inline-flex items-center gap-1.5" href={url} target="_blank" rel="noopener nofollow ugc">{label}<ExternalLink class="size-3.5" aria-hidden="true" /><span class="sr-only">(opens in a new tab)</span></a></li>{/each}</ul>
			</section>
		{/if}
		{#if languages.length}<LanguageBar {languages} />{/if}
		{#if project.tags.length}
			<section aria-label="Tags" class="panel p-5">
				<h2 class="mb-2 text-base">Tags</h2>
				<ul class="flex flex-wrap gap-1.5">{#each project.tags as tag (tag.slug)}<li><a href="/tags/{tag.slug}" class="bg-muted block rounded-full px-3 py-1 text-sm hover:underline">{tag.name}</a></li>{/each}</ul>
			</section>
		{/if}
	</div>
{/snippet}
