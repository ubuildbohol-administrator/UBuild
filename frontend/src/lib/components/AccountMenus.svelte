<script lang="ts">
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import LayoutDashboard from '@lucide/svelte/icons/layout-dashboard';
	import LogOut from '@lucide/svelte/icons/log-out';
	import Pencil from '@lucide/svelte/icons/pencil';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import UserRound from '@lucide/svelte/icons/user-round';
	import { enhance } from '$app/forms';
	import { VERIFICATION } from '#lib/format.ts';
	import type { Me } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import NotificationMenu from './NotificationMenu.svelte';
	import Verified from './Verified.svelte';
	import { buttonVariants } from './ui/button/index.ts';
	import * as Menu from './ui/dropdown-menu/index.ts';

	let { me, email }: { me: Me; email: string } = $props();
	let signOut = $state<HTMLFormElement>();
	const verified = $derived(me.verification_status === 'verified');
	const links = $derived([
		{ href: '/dashboard', label: 'Dashboard', icon: LayoutDashboard },
		{ href: '/dashboard/projects', label: 'My projects', icon: FolderOpen },
		{ href: `/u/${me.person.handle}`, label: 'Public profile', icon: UserRound },
		...(me.role === 'member' ? [] : [{ href: '/admin', label: 'Administration', icon: ShieldCheck }])
	]);
	const row = 'cursor-pointer gap-3 rounded-md px-3 py-2.5 font-medium [&_svg]:!size-4.5';
</script>

<NotificationMenu {me} />
<Menu.Root>
	<Menu.Trigger>
		{#snippet child({ props })}
			<button type="button" class="rounded-full" {...props}><Avatar person={me.person} class="size-9 text-xs" /><span class="sr-only">Your account</span></button>
		{/snippet}
	</Menu.Trigger>
	<Menu.Content align="end" collisionPadding={12} class="w-[min(21rem,calc(100vw-2rem))] rounded-xl p-2 shadow-xl">
		<div class="flex items-center gap-3.5 px-2 pt-2 pb-3">
			<Menu.Item class="relative shrink-0 cursor-pointer rounded-full p-0">
				{#snippet child({ props })}
					<a href="/settings" {...props}>
						<Avatar person={me.person} class="size-14 text-base" />
						<span class="bg-card text-foreground shadow-lift absolute -right-0.5 -bottom-0.5 flex size-6 items-center justify-center rounded-full"><Pencil class="!size-3" aria-hidden="true" /></span>
						<span class="sr-only">Edit your profile and picture</span>
					</a>
				{/snippet}
			</Menu.Item>
			<div class="min-w-0">
				<p class="flex items-center gap-1.5 text-base leading-tight font-semibold"><span class="truncate">{me.person.name}</span>{#if verified}<Verified class="size-4.5" />{/if}</p>
				<p class="text-muted-foreground mt-0.5 truncate text-sm">{email}</p>
				{#if me.suspended || !verified}<p class="text-warning mt-0.5 text-sm font-medium">{me.suspended ? 'Suspended' : `Verification: ${VERIFICATION[me.verification_status]}`}</p>{/if}
			</div>
		</div>
		<Menu.Item>
			{#snippet child({ props })}<a href="/settings/account" {...props} class="{buttonVariants({ variant: 'outline' })} data-highlighted:bg-accent w-full outline-hidden">Manage your account</a>{/snippet}
		</Menu.Item>
		<Menu.Separator class="mx-1 my-2" />
		{#each links as { href, label, icon: Icon } (href)}
			<Menu.Item class={row}>{#snippet child({ props })}<a {href} {...props}><Icon aria-hidden="true" />{label}</a>{/snippet}</Menu.Item>
		{/each}
		<Menu.Separator class="mx-1 my-2" />
		<Menu.Item class={row} onSelect={() => signOut?.requestSubmit()}><LogOut aria-hidden="true" />Sign out</Menu.Item>
	</Menu.Content>
</Menu.Root>
<form bind:this={signOut} method="POST" action="/sign-out" use:enhance hidden></form>
