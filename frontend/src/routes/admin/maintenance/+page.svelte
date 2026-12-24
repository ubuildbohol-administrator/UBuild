<script lang="ts">
	import CircleCheck from '@lucide/svelte/icons/circle-check';
	import LoaderCircle from '@lucide/svelte/icons/loader-circle';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import { enhance, type SubmitFunction } from '$app/forms';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { toast } from '#lib/toast.svelte.ts';

	let { data } = $props();
	const on = $derived(data.on);
	let saving = $state(false);

	const submit: SubmitFunction = () => {
		const next = !on;
		saving = true;
		return async ({ result, update }) => {
			saving = false;
			if (result.type === 'success') {
				await update();
				toast(next ? 'Maintenance mode is on. Visitors now see the maintenance page.' : 'Maintenance mode is off. The site is open again.');
			} else if (result.type === 'failure') toast(String(result.data?.message ?? 'The switch did not work. Try again.'), 'error');
			else if (result.type === 'error') toast('The switch did not work. Try again.', 'error');
			else if (result.type === 'redirect') await update();
		};
	};
</script>

<svelte:head><title>Maintenance | UBuild</title></svelte:head>
<div class="space-y-5">
	<div>
		<h1>Maintenance mode</h1>
		<p class="text-muted-foreground mt-1 max-w-prose">Close UBuild to visitors while you work on it. Everyone sees a friendly “under maintenance” page; you and other staff keep full access, so you can switch it back on from here.</p>
	</div>

	<div class={['panel p-5 sm:p-6', on && 'border-warning']}>
		{#if on}
			<div class="flex items-start gap-3">
				<TriangleAlert class="text-warning size-6 shrink-0" aria-hidden="true" />
				<div class="min-w-0 space-y-1">
					<h2 class="text-base">Maintenance mode is on</h2>
					<p class="text-muted-foreground text-sm">Visitors can’t use UBuild right now. A sign-in link was emailed to <strong class="text-foreground font-semibold">ubuild.bohol@gmail.com</strong> so the site can be reopened straight from the inbox.</p>
				</div>
			</div>
			<form method="POST" use:enhance={submit} class="mt-5">
				<input type="hidden" name="on" value="false" />
				<Button type="submit" disabled={saving}>
					{#if saving}<LoaderCircle class="size-4 animate-spin" aria-hidden="true" />Opening…{:else}Turn off maintenance mode{/if}
				</Button>
			</form>
		{:else}
			<div class="flex items-start gap-3">
				<CircleCheck class="text-success size-6 shrink-0" aria-hidden="true" />
				<div class="min-w-0 space-y-1">
					<h2 class="text-base">The site is open</h2>
					<p class="text-muted-foreground text-sm">Everyone can use UBuild normally. Turning on maintenance mode shows the maintenance page to visitors and emails a reopen link to ubuild.bohol@gmail.com.</p>
				</div>
			</div>
			<form method="POST" use:enhance={submit} class="mt-5">
				<input type="hidden" name="on" value="true" />
				<Button type="submit" variant="destructive" disabled={saving}>
					{#if saving}<LoaderCircle class="size-4 animate-spin" aria-hidden="true" />Turning on…{:else}Turn on maintenance mode{/if}
				</Button>
			</form>
		{/if}
	</div>
</div>
