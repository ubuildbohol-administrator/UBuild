<script lang="ts">
	import { enhance } from '$app/forms';
	import { goto } from '$app/navigation';
	import { VERIFICATION } from '#lib/format.ts';
	import type { Me } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import NotificationMenu from './NotificationMenu.svelte';
	import * as Menu from './ui/dropdown-menu/index.ts';

	let { me }: { me: Me } = $props();
	let signOut = $state<HTMLFormElement>();
</script>

<NotificationMenu {me} />
<Menu.Root>
	<Menu.Trigger>
		{#snippet child({ props })}
			<button type="button" class="rounded-full" {...props}><Avatar person={me.person} class="size-9 text-xs" /><span class="sr-only">Your account</span></button>
		{/snippet}
	</Menu.Trigger>
	<Menu.Content align="end" class="w-56">
		<div class="px-2 py-1.5 text-sm">
			<p class="truncate font-semibold">{me.person.name}</p>
			<p class="text-muted-foreground">{me.suspended ? 'Suspended' : VERIFICATION[me.verification_status]}</p>
		</div>
		<Menu.Separator />
		{#each [['/dashboard', 'Dashboard'], [`/u/${me.person.handle}`, 'Public profile'], ['/dashboard/bookmarks', 'Bookmarks'], ['/settings', 'Settings'], ...(me.role === 'member' ? [] : [['/admin', 'Administration']])] as [href, label] (href)}
			<Menu.Item onSelect={() => goto(href!)}>{label}</Menu.Item>
		{/each}
		<Menu.Separator />
		<Menu.Item onSelect={() => signOut?.requestSubmit()}>Sign out</Menu.Item>
	</Menu.Content>
</Menu.Root>
<form bind:this={signOut} method="POST" action="/sign-out" use:enhance hidden></form>
