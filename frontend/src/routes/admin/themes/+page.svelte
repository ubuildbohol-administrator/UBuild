<script lang="ts">
	import Check from '@lucide/svelte/icons/check';
	import LoaderCircle from '@lucide/svelte/icons/loader-circle';
	import { enhance, type SubmitFunction } from '$app/forms';
	import Avatar from '#lib/components/Avatar.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { look, wear } from '#lib/look.svelte.ts';
	import { SEASONS, type Season } from '#lib/seasons.ts';
	import { toast } from '#lib/toast.svelte.ts';

	let { data } = $props();
	const current = $derived(look.chosen ?? data.season);
	let saving = $state<Season>();

	/** The page changes the moment the button is pressed, and changes back if the server refuses. */
	const choose =
		(id: Season): SubmitFunction =>
		({ submitter, cancel }) => {
			if (saving) return cancel();
			const before = current;
			saving = id;
			wear(id, submitter);
			return async ({ result, update }) => {
				saving = undefined;
				if (result.type === 'success') toast(`${SEASONS[id].label} is on for everyone.`);
				else {
					wear(before, null);
					if (result.type === 'failure') toast(String(result.data?.message ?? 'The theme could not be changed. Try again.'), 'error');
					else if (result.type === 'error') toast('The theme could not be changed. Try again.', 'error');
				}
				// Nothing else on the site depends on the theme, so there is nothing to load again.
				if (result.type === 'redirect') await update();
			};
		};
</script>

<svelte:head><title>Themes | UBuild</title></svelte:head>
<div class="space-y-5">
	<div>
		<h1>Themes</h1>
		<p class="text-muted-foreground mt-1 max-w-prose">Dress up the whole site for everyone. Visitors see a change within a minute, the next time they open or reload UBuild. It stays until you choose another one.</p>
	</div>
	<ul class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
		{#each Object.entries(SEASONS) as [key, season] (key)}
			{const id = $derived(key as Season)}
			{const on = $derived(current === id)}
			<li class={['panel flex flex-col p-4 outline-2 outline-offset-2', on ? 'outline-primary' : 'outline-transparent', id === 'none' && 'sm:col-span-2 xl:col-span-3']} aria-current={on || undefined}>
				<!-- Drawn in the theme's own colours. -->
				<div data-season={id} class="bg-background flex h-40 items-center justify-center gap-8 rounded-lg px-6 pt-5" aria-hidden="true">
					<Avatar person={data.me.person} class="size-18 text-lg" />
					<div class="max-w-60 flex-1 space-y-2">
						<div class="bg-foreground h-2.5 w-3/4 rounded-full"></div>
						<div class="bg-muted-foreground h-2 w-full rounded-full opacity-60"></div>
						<div class="flex gap-2 pt-1"><span class="bg-primary h-6 w-14 rounded-full"></span><span class="bg-block size-6 rounded-sm"></span><span class="bg-gold size-6 rounded-sm"></span></div>
					</div>
				</div>
				<div class="mt-4 flex items-center justify-between gap-3">
					<div class="min-w-0"><h2 class="text-base">{season.label}</h2><p class="text-muted-foreground text-sm">{season.text}</p></div>
					{#if on}
							{const busy = $derived(saving === id)}
						<span class={['flex h-9 shrink-0 items-center gap-1.5 text-sm font-semibold', busy ? 'text-muted-foreground' : 'text-success']} role="status">
							{#if busy}<LoaderCircle class="size-4 animate-spin" aria-hidden="true" />Saving{:else}<Check class="size-4" aria-hidden="true" />In use{/if}
						</span>
					{:else}<form method="POST" use:enhance={choose(id)}><input type="hidden" name="theme" value={id} /><Button type="submit" size="sm" variant="outline" disabled={!!saving}>Use<span class="sr-only">{` ${season.label}`}</span></Button></form>{/if}
				</div>
			</li>
		{/each}
	</ul>
</div>
