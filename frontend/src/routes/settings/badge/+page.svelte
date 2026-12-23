<script lang="ts">
	import { enhance } from '$app/forms';
	import Avatar from '#lib/components/Avatar.svelte';
	import Verified from '#lib/components/Verified.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import * as Dialog from '#lib/components/ui/dialog/index.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
	const me = $derived(data.me);
	const [title, text] = $derived(
		me.badge === 'accepted'
			? ['The badge is yours', 'It stays beside your name for good. Thank you for building here from the start.']
			: me.badge === 'ready'
				? ['Your badge is ready', 'Your project is published, so you can claim the badge we made for the first 20 builders. It is free and yours for good.']
				: ['Publish a project, claim this badge', 'You are one of the first 20 members. Publish one project, or join the team of one, and this badge is yours for good, free.']
	);
	let busy = $state(false);
	let welcome = $state(false);
</script>

{#snippet name()}
	<div class="bg-muted flex max-w-full items-center gap-3 justify-self-center rounded-lg p-3 pr-5 text-left">
		<Avatar person={me.person} class="size-11 text-sm" />
		<p class="min-w-0"><span class="flex items-center gap-1 font-semibold"><span class="truncate">{me.person.name}</span><Verified pioneer class="size-4.5" /></span><span class="text-muted-foreground block truncate text-sm">@{me.person.handle}</span></p>
	</div>
{/snippet}

<svelte:head><title>Verified badge | UBuild</title></svelte:head>
<section class="panel mx-auto flex max-w-xl flex-col items-center gap-5 px-6 py-10 text-center sm:px-10 sm:py-14">
	<Verified pioneer class="size-24" />
	<div class="space-y-2">
		<h1 class="text-balance">{title}</h1>
		<p class="text-muted-foreground text-pretty">{text}</p>
	</div>
	{@render name()}
	{#if me.badge === 'accepted'}<Button size="lg" href="/u/{me.person.handle}">See your profile</Button>
	{:else if me.badge === 'ready'}<form method="POST" use:enhance={submit({ busy: (b) => (busy = b), done: () => (welcome = true) })}><Button type="submit" size="lg" aria-busy={busy} disabled={busy}>Claim the badge</Button></form>
	{:else}<Button size="lg" href="/submit">Submit a project</Button>{/if}
</section>

<Dialog.Root bind:open={welcome}>
	<Dialog.Content class="rounded-xl px-6 py-9 text-center sm:max-w-md">
		<Verified pioneer class="motion-safe:animate-in zoom-in-50 spin-in-45 fade-in-0 size-28 justify-self-center duration-700" />
		<Dialog.Header class="sm:text-center">
			<Dialog.Title class="text-2xl leading-tight font-bold text-balance">Welcome to the first 20</Dialog.Title>
			<Dialog.Description class="text-base text-pretty">You are verified. Everyone on UBuild now sees this badge beside your name.</Dialog.Description>
		</Dialog.Header>
		{@render name()}
		<Button size="lg" class="mt-2" href="/u/{me.person.handle}">See your profile</Button>
	</Dialog.Content>
</Dialog.Root>
