<script lang="ts">
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ProjectGrid from '#lib/components/ProjectGrid.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import Verified from '#lib/components/Verified.svelte';

	let { data } = $props();
	const STEPS = [
		['Get verified', 'An administrator confirms that you study or studied at the University of Bohol.'],
		['Publish a project', 'Add a logo, screenshots and a clear description, then send it for review.'],
		['Get picked', 'The UBuild team chooses projects worth a closer look. Votes are not needed, and places are not sold.']
	];
</script>

<svelte:head><title>Spotlight | UBuild</title><meta name="description" content="Student projects hand-picked by the UBuild team at the University of Bohol." /></svelte:head>
<div class="wrap space-y-14 py-8 sm:py-10">
	<section class="space-y-6">
		<div>
			<h1>Spotlight</h1>
			<p class="text-muted-foreground mt-2 max-w-3xl text-lg">Projects hand-picked by the UBuild team. Every one is led by a verified <Verified class="mb-0.5 size-5" /> student or alumnus.</p>
		</div>
		{#if data.projects.length}<ProjectGrid projects={data.projects} level="h2" priority />
		{:else}<EmptyState icon={Sparkles} title="The first pick is still open" text="Publish a project, and it could be the one shown here."><Button href="/submit">Submit a project</Button></EmptyState>{/if}
	</section>
	<section aria-labelledby="how" class="sharpen">
		<h2 id="how" class="mb-4">How to get in</h2>
		<ol class="panel grid gap-6 p-6 sm:grid-cols-3 sm:gap-8 sm:p-8">
			{#each STEPS as [title, text], i (title)}<li><span class="num app-icon bg-muted flex size-10 items-center justify-center font-bold" aria-hidden="true">{i + 1}</span><h3 class="mt-3 text-base">{title}</h3><p class="text-muted-foreground mt-1 text-sm">{text}</p></li>{/each}
		</ol>
	</section>
</div>
