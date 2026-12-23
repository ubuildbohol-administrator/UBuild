<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import { enhance } from '$app/forms';
	import Avatar from '#lib/components/Avatar.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit } from '#lib/form.ts';
	import { SEASONS } from '#lib/seasons.ts';

	let { data } = $props();
</script>

<svelte:head><title>Themes | UBuild</title></svelte:head>
<div class="space-y-5">
	<div>
		<h1>Themes</h1>
		<p class="text-muted-foreground mt-1 max-w-prose">Dress up the whole site for everyone. Visitors see a change within a minute, the next time they open or reload UBuild. It stays until you choose another one.</p>
	</div>
	<ul class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
		{#each Object.entries(SEASONS) as [id, season] (id)}
			{const on = $derived(data.season === id)}
			<li class="panel flex flex-col p-4" aria-current={on || undefined}>
				<!-- Drawn in the theme's own colours. -->
				<div data-season={id} class="bg-background flex h-32 items-center gap-4 rounded-lg px-5" aria-hidden="true">
					<Avatar person={data.me.person} class="mt-4 size-16 text-lg" />
					<div class="flex-1 space-y-2">
						<div class="bg-foreground h-2.5 w-3/4 rounded-full"></div>
						<div class="bg-muted-foreground h-2 w-full rounded-full opacity-60"></div>
						<div class="flex gap-2 pt-1"><span class="bg-primary h-6 w-14 rounded-full"></span><span class="bg-block size-6 rounded-sm"></span><span class="bg-gold size-6 rounded-sm"></span></div>
					</div>
				</div>
				<div class="mt-4 flex flex-1 items-center justify-between gap-3">
					<div class="min-w-0"><h2 class="text-base">{season.label}</h2><p class="text-muted-foreground text-sm">{season.text}</p></div>
					{#if on}<span class="text-success flex h-9 shrink-0 items-center gap-1.5 text-sm font-semibold"><Check class="size-4" aria-hidden="true" />In use</span>
					{:else}<form method="POST" use:enhance={submit({ success: `${season.label} is on.` })}><input type="hidden" name="theme" value={id} /><Button type="submit" size="sm" variant="outline">Use<span class="sr-only">{` ${season.label}`}</span></Button></form>{/if}
				</div>
			</li>
		{/each}
	</ul>
</div>
