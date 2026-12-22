<script lang="ts">
	import Plus from '@lucide/svelte/icons/plus';
	import { count, plural } from '#lib/format.ts';
	import type { DepartmentCount, RankedProject } from '#lib/types.ts';
	import DepartmentIcon from './DepartmentIcon.svelte';
	import ProjectTile from './ProjectTile.svelte';

	/** The logo's U, built from the first nine departments. The gold block is the reader's own, and the week's leader stands in the middle. */
	let { departments, projects, leader }: { departments: DepartmentCount[]; projects: number; leader?: RankedProject } = $props();
	// Row and column of each block, in the order a pen would draw the U. The tenth place, top right, is the gold one.
	const PLACES = ['1 / 1', '2 / 1', '3 / 1', '4 / 1', '4 / 2', '4 / 3', '4 / 4', '3 / 4', '2 / 4'];
	const look = 'flex size-full flex-col items-center justify-center gap-1 rounded-[inherit] text-xs font-semibold transition-transform duration-200 hover:-translate-y-1 sm:gap-1.5 sm:text-sm';
</script>

<div class="relative mx-auto w-full max-w-lg">
	<ul class="grid grid-cols-4 gap-2" aria-label="Departments">
		{#each PLACES as place, i (place)}
			{const department = $derived(departments[i])}
			<li style:grid-area={place} style:--i={i} class="rounded-lg {place === '4 / 1' ? 'rounded-bl-[2.75rem]' : ''} {place === '4 / 4' ? 'rounded-br-[2.75rem]' : ''}" aria-hidden={department ? undefined : 'true'}>
				{#if department}
					<a href="/discover?department={department.slug}" title={department.name} class="{look} bg-block text-white">
						<DepartmentIcon name={department.icon} class="size-6 sm:size-7" /><span>{department.abbr}<span class="sr-only">, {department.name}</span></span>
					</a>
				{:else}<span class="{look} bg-block"></span>{/if}
			</li>
		{/each}
		<li style:grid-area="1 / 4" style:--i={PLACES.length} class="rounded-lg">
			<a href="/submit" class="{look} bg-gold text-gold-foreground"><Plus class="size-6 sm:size-7" strokeWidth={2.5} aria-hidden="true" /><span>Yours<span class="sr-only">: submit a project</span></span></a>
		</li>
	</ul>
	<div class="absolute inset-x-1/4 top-0 bottom-1/4 flex flex-col items-center justify-center px-3 pb-2 text-center sm:px-5">
		{#if leader}
			<a href="/projects/{leader.project.slug}" class="group flex w-full flex-col items-center rounded-lg">
				<ProjectTile project={leader.project} class="size-16 sm:size-24" />
				<span class="text-muted-foreground mt-2 text-xs sm:mt-3 sm:text-sm">Top 1 this week</span>
				<strong class="line-clamp-2 w-full text-sm leading-snug font-bold group-hover:underline sm:text-lg">{leader.project.title}</strong>
				<span class="num text-muted-foreground mt-0.5 text-xs sm:mt-1 sm:text-sm">{leader.project.department.abbr}, {plural(leader.period_votes, 'vote')}</span>
			</a>
		{:else if projects}<p><strong class="num block text-5xl leading-none font-extrabold tracking-tight sm:text-6xl">{count(projects)}</strong><span class="text-muted-foreground mt-1.5 block text-sm sm:text-base">{projects === 1 ? 'project' : 'projects'} so far</span></p>
		{:else}<p class="text-lg font-semibold">The first block is yours.</p>{/if}
	</div>
</div>

<style>
	li {
		aspect-ratio: 5 / 4;
		animation: lay 0.35s calc(var(--i) * 25ms) cubic-bezier(0.2, 0.8, 0.3, 1) backwards;
	}
	@keyframes lay {
		from {
			opacity: 0;
			transform: translateY(-1.25rem);
		}
	}
</style>
