<script lang="ts">
	import BriefcaseBusiness from '@lucide/svelte/icons/briefcase-business';
	import CalendarDays from '@lucide/svelte/icons/calendar-days';
	import GraduationCap from '@lucide/svelte/icons/graduation-cap';
	import type { Snippet } from 'svelte';
	import { AFFILIATION, count, date } from '#lib/format.ts';
	import type { FoundPerson } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import Badges from './Badges.svelte';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import Verified from './Verified.svelte';

	/** A person laid out like an ID card: the top of the profile page, and a search result when `link` is set. */
	type Props = { person: Omit<FoundPerson, 'projects' | 'votes'> & { projects?: number; votes?: number }; link?: boolean; action?: Snippet; children?: Snippet };
	let { person, link = false, action, children }: Props = $props();
</script>

<article class="panel id-card relative h-full {link ? 'group p-5 sm:p-6' : 'p-6 sm:p-9'}">
	<div class="flex flex-col gap-5 sm:flex-row {link ? 'sm:gap-5' : 'sm:gap-8'}">
		<Avatar {person} class={link ? 'size-20 text-xl' : 'size-28 text-3xl sm:size-36 sm:text-4xl'} />
		<div class="min-w-0 flex-1">
			<svelte:element this={link ? 'h2' : 'h1'} class="flex items-center gap-1.5 {link ? 'text-xl' : 'text-3xl sm:text-4xl'}">
				{#if link}<a href="/u/{person.handle}" class="truncate group-hover:underline after:absolute after:inset-0">{person.name}</a>{:else}<span class="min-w-0">{person.name}</span>{/if}
				{#if person.verified}<Verified pioneer={person.pioneer} ceo={person.ceo} class={link ? 'size-5' : 'size-7'} />{/if}
			</svelte:element>
			<p class="text-muted-foreground mt-1 truncate">@{person.handle}</p>
			{#if person.badges?.length}<div class="mt-3"><Badges badges={person.badges} max={link ? 3 : undefined} /></div>{/if}
			{#if person.bio}<p class="mt-3 max-w-2xl whitespace-pre-line {link ? 'line-clamp-2' : ''}">{person.bio}</p>{/if}
			<ul class="text-muted-foreground mt-3 flex flex-wrap gap-x-5 gap-y-1.5 text-sm">
				<li class="flex items-center gap-1.5">{#if AFFILIATION[person.affiliation]}<GraduationCap class="size-4 shrink-0" aria-hidden="true" />{:else}<BriefcaseBusiness class="size-4 shrink-0" aria-hidden="true" />{/if}{AFFILIATION[person.affiliation] ?? person.affiliation}</li>
				<li class="flex items-center gap-1.5"><DepartmentIcon name={person.department.icon} class="size-4 shrink-0" />{person.department.name}</li>
				<li class="flex items-center gap-1.5"><CalendarDays class="size-4 shrink-0" aria-hidden="true" />Joined {date(person.joined_at)}</li>
			</ul>
			{#if person.projects !== undefined}
				<p class="num mt-3 flex gap-5"><span><strong>{count(person.projects)}</strong> {person.projects === 1 ? 'project' : 'projects'}</span><span><strong>{count(person.votes ?? 0)}</strong> {person.votes === 1 ? 'vote' : 'votes'}</span></p>
			{/if}
			{@render children?.()}
		</div>
		{@render action?.()}
	</div>
</article>

<style>
	/* The right side of a printed card. It fades out towards the text, and on phones it sits beside the photo. */
	.id-card {
		isolation: isolate;
	}
	.id-card::before {
		content: '';
		position: absolute;
		inset: 0 0 auto auto;
		z-index: -1;
		width: 60%;
		height: 9rem;
		border-radius: inherit;
		background: url('../assets/id-card-light.webp') center / cover;
		mask: linear-gradient(to right, transparent, black 45%) intersect, linear-gradient(to top, transparent, black 40%);
	}
	@media (min-width: 40rem) {
		.id-card {
			padding-right: 27%;
		}
		.id-card::before {
			width: 40%;
			height: 100%;
			mask: linear-gradient(to right, transparent, black 45%);
		}
	}
	:global([data-theme='dark']) .id-card::before {
		background-image: url('../assets/id-card-dark.webp');
	}
	@media (prefers-color-scheme: dark) {
		:global(:root:not([data-theme='light'])) .id-card::before {
			background-image: url('../assets/id-card-dark.webp');
		}
	}
</style>
