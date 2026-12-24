<script lang="ts">
	import Avatar from '#lib/components/Avatar.svelte';
	import Collab from '#lib/components/Collab.svelte';
	import Countdown from '#lib/components/Countdown.svelte';
	import DepartmentIcon from '#lib/components/DepartmentIcon.svelte';
	import PersonName from '#lib/components/PersonName.svelte';
	import ProjectImage from '#lib/components/ProjectImage.svelte';
	import ProjectTile from '#lib/components/ProjectTile.svelte';
	import SpotlightScene from '#lib/components/SpotlightScene.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { date, plural } from '#lib/format.ts';

	let { data } = $props();
	const spotlight = $derived(data.spotlight);
	const project = $derived(spotlight.project);
</script>

<svelte:head><title>Spotlight of the week | UBuild</title><meta name="description" content="One University of Bohol student project a week, chosen by the UBuild senators." /></svelte:head>

<!-- Always night here, so the lamps have something to light. -->
<section class="stage" aria-labelledby="spotlight">
	<SpotlightScene />
	<div class="wrap">
		<div class="room flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1">
			<h1 id="spotlight" class="text-xl sm:text-2xl">Spotlight of the week</h1>
			{#if spotlight.since}<p class="text-muted-foreground text-sm">On the billboard since {date(spotlight.since)}</p>{/if}
		</div>

		<div class="rig" style:--dept={project?.department.color ?? 'var(--block)'}>
			<div class="lamps" aria-hidden="true">
				{#each { length: 4 }, i (i)}<svg viewBox="0 0 48 40" class={i > 1 ? 'max-sm:hidden' : ''}><path d="M24 40V14" /><rect x="8" y="4" width="32" height="10" rx="3" /><rect class="bulb" x="12" y="14" width="24" height="3" rx="1.5" /></svg>{/each}
			</div>
			<article class="face">
				{#if project}
					<div class="picture">
						{#if project.cover}<ProjectImage image={project.cover} alt={project.cover.alt ?? ''} variant="full" priority sizes="(min-width: 1024px) 720px, 100vw" class="absolute inset-0 size-full object-cover" />
						{:else if project.logo}<span class="absolute inset-0 flex items-center justify-center"><ProjectTile {project} class="size-40 lg:size-60" /></span>
						{:else}<span class="text-foreground absolute inset-0 flex items-center justify-center"><DepartmentIcon name={project.department.icon} class="size-32 opacity-70 lg:size-48" /></span>{/if}
					</div>
					<div class="copy">
						{#if project.logo && project.cover}<ProjectTile {project} class="mb-4 size-14" />{/if}
						<h2 class="name line-clamp-3">{project.title}</h2>
						<p class="mt-4 line-clamp-3 lg:line-clamp-2 lg:text-lg">{project.short_description}</p>
						<div class="mt-6 flex min-w-0 items-center gap-3"><Avatar person={project.creator} class="size-9 text-xs" /><PersonName person={project.creator} class="font-semibold" /><Collab team={project.team} title={project.title} /></div>
						<Button href="/projects/{project.slug}" size="lg" class="bg-gold text-gold-foreground hover:bg-gold/90 mt-7 self-start">See the project</Button>
					</div>
				{:else}
					<div class="copy open">
						<h2 class="name">This space is open</h2>
						<p class="mt-4 max-w-md lg:text-lg">Publish a project, and the senators could put it here next Monday.</p>
						<Button href="/submit" size="lg" class="bg-gold text-gold-foreground hover:bg-gold/90 mt-7">Submit a project</Button>
					</div>
				{/if}
				<div class="light" aria-hidden="true"></div>
			</article>
			<div class="walk" aria-hidden="true"></div>
			<div class="stand">
				<div class="min-w-0">
					{#if spotlight.senators.length}
						<h2 class="text-base">{spotlight.votes ? `Chosen by ${plural(spotlight.votes, 'senator')}` : 'The senators'}</h2>
						<ul class="mt-5 flex flex-wrap gap-x-4 gap-y-5">
							{#each spotlight.senators as senator (senator.id)}<li><a href="/u/{senator.handle}" title={senator.name} class="block rounded-full"><Avatar person={senator} class="size-9 text-xs" /><span class="sr-only">{senator.name}</span></a></li>{/each}
						</ul>
					{:else}<h2 class="text-base">The senators’ first vote is coming</h2>{/if}
				</div>
				<div class="space-y-2 lg:max-w-sm lg:text-right">
					<Countdown until={spotlight.next_at} label="Next project in" />
					<p class="text-muted-foreground text-sm">Up to ten senators choose one project a week. The <a class="link" href="/leaderboard">leaderboard</a> is different: there, everyone’s votes count.</p>
				</div>
			</div>
		</div>
	</div>
</section>

<style>
	.stage {
		--night: #070a14;
		--steel: #3b465f;
		--glow: #ffe2a3;
		/* Set here one by one: the site's own tokens were already resolved for the visitor's theme. */
		--background: var(--night);
		--foreground: #e7ebf4;
		--card: #161e31;
		--popover: var(--card);
		--popover-foreground: var(--foreground);
		--muted: #2a3551;
		--muted-foreground: #b3bdd1;
		--primary: #b9c8ff;
		--border: #28334d;
		color-scheme: dark;
		position: relative;
		display: flex;
		align-items: center;
		min-height: calc(100dvh - 5rem - var(--tabs));
		padding-block: 1.5rem 2.5rem;
		background: var(--night);
		color: var(--foreground);
		overflow: clip;
	}
	.wrap {
		position: relative;
		z-index: 1;
	}
	/* A clean, solid room so the title never fights the scene behind it. */
	.room {
		padding: 0.8rem 1.15rem;
		border-radius: 1rem;
		background: linear-gradient(100deg, rgba(7, 10, 20, 0.93), rgba(7, 10, 20, 0.84) 92%);
		border: 1px solid rgba(255, 255, 255, 0.08);
		box-shadow:
			inset 0 1px 0 rgba(255, 255, 255, 0.05),
			0 10px 30px -18px #000;
		backdrop-filter: blur(7px);
		-webkit-backdrop-filter: blur(7px);
	}
	.rig {
		margin-top: 1.25rem;
	}
	.lamps {
		display: flex;
		justify-content: space-around;
		padding-inline: 4%;
	}
	.lamps svg {
		width: 2.75rem;
		fill: var(--steel);
		stroke: var(--steel);
		stroke-width: 3;
	}
	.bulb {
		fill: var(--glow);
		stroke: none;
	}
	.face {
		position: relative;
		display: grid;
		overflow: hidden;
		border: 0.5rem solid var(--steel);
		border-radius: 0.5rem;
		background: color-mix(in oklab, var(--dept) 34%, var(--night));
		box-shadow: 0 0 7rem -2rem color-mix(in oklab, var(--glow) 45%, transparent);
	}
	.picture {
		position: relative;
		aspect-ratio: 16 / 10;
	}
	.copy {
		display: flex;
		min-width: 0;
		flex-direction: column;
		justify-content: center;
		padding: 1.75rem 1.5rem 2rem;
	}
	.open {
		align-items: center;
		min-height: 24rem;
		text-align: center;
	}
	.name {
		overflow-wrap: break-word;
		font-size: clamp(1.875rem, min(3.3vw, 5.6dvh), 3.25rem);
		font-weight: 800;
		line-height: 1.04;
	}
	/* What the lamps throw on the board. It lies over the picture and never takes a click. */
	.light {
		position: absolute;
		inset: 0;
		pointer-events: none;
		background: radial-gradient(60% 75% at 50% 0, color-mix(in oklab, var(--glow) 26%, transparent), transparent);
		mix-blend-mode: soft-light;
		animation: lamps-on 1.1s steps(1) both;
	}
	.bulb {
		animation: lamps-on 1.1s steps(1) both;
	}
	/* The walkway for whoever changes the poster. */
	.walk {
		height: 0.75rem;
		margin-inline: 2%;
		background: repeating-linear-gradient(90deg, var(--steel) 0 2px, transparent 2px 1.5rem), linear-gradient(var(--steel) 0 0) bottom / 100% 3px no-repeat;
	}
	.stand {
		display: grid;
		gap: 2rem;
		margin-inline: 6%;
		padding: 2rem 1.25rem 1.75rem;
		border-inline: 0.75rem solid var(--steel);
		background: linear-gradient(rgba(7, 10, 20, 0.74), rgba(7, 10, 20, 0.93));
		box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.06);
		backdrop-filter: blur(7px);
		-webkit-backdrop-filter: blur(7px);
	}
	@media (width >= 64rem) {
		.face {
			grid-template-columns: minmax(0, 1.75fr) minmax(0, 1fr);
			min-height: clamp(22rem, calc(100dvh - 24rem), 34rem);
		}
		.picture {
			aspect-ratio: auto;
		}
		.copy {
			padding: 2rem 2.25rem;
		}
		.open {
			grid-column: 1 / -1;
			min-height: 0;
		}
		.stand {
			grid-template-columns: minmax(0, 1fr) auto;
			padding-inline: 2.5rem;
		}
	}
	/* On short laptop screens the cover says enough, and the whole board fits. */
	@media (width >= 64rem) and (height < 53rem) {
		.copy > :global(.app-icon) {
			display: none;
		}
	}
	@keyframes lamps-on {
		0%, 24% { opacity: 0; }
		12%, 36% { opacity: 0.6; }
		48% { opacity: 0.2; }
		60%, 100% { opacity: 1; }
	}
	@media (prefers-reduced-motion: reduce) {
		.light,
		.bulb {
			animation: none;
		}
	}
</style>
