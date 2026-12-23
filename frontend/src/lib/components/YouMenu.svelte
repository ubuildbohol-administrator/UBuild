<script lang="ts">
	import Bell from '@lucide/svelte/icons/bell';
	import Bookmark from '@lucide/svelte/icons/bookmark';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import IdCard from '@lucide/svelte/icons/id-card';
	import KeyRound from '@lucide/svelte/icons/key-round';
	import Landmark from '@lucide/svelte/icons/landmark';
	import LogOut from '@lucide/svelte/icons/log-out';
	import QrCode from '@lucide/svelte/icons/qr-code';
	import Scale from '@lucide/svelte/icons/scale';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import Smartphone from '@lucide/svelte/icons/smartphone';
	import SunMoon from '@lucide/svelte/icons/sun-moon';
	import UserPlus from '@lucide/svelte/icons/user-plus';
	import UserRound from '@lucide/svelte/icons/user-round';
	import { enhance } from '$app/forms';
	import { install, startInstall } from '#lib/install.svelte.ts';
	import type { Me } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import ThemeToggle from './ThemeToggle.svelte';
	import Verified from './Verified.svelte';

	/** The You tab on phones: who you are, then every place of yours, one row each. */
	let { me, projects }: { me: Me; projects: number } = $props();
	type Row = { href: string; label: string; icon: typeof Bell; count?: number; quiet?: boolean };
	const groups: Row[][] = $derived([
		[
			{ href: '/dashboard/projects', label: 'My projects', icon: FolderOpen, count: projects, quiet: true },
			{ href: '/dashboard/id', label: 'My ID', icon: QrCode },
			{ href: '/dashboard/notifications', label: 'Notifications', icon: Bell, count: me.unread },
			{ href: '/dashboard/invitations', label: 'Invitations', icon: UserPlus, count: me.invitations },
			{ href: '/dashboard/bookmarks', label: 'Bookmarks', icon: Bookmark },
			...(me.senator ? [{ href: '/dashboard/senate', label: 'Senate', icon: Landmark }] : [])
		],
		[
			{ href: '/settings', label: 'Edit public profile', icon: UserRound },
			{ href: '/settings/identity', label: 'Personal details', icon: IdCard },
			{ href: '/settings/account', label: 'Account and security', icon: KeyRound },
			...(me.role === 'member' ? [] : [{ href: '/admin', label: 'Administration', icon: ShieldCheck }])
		],
		[
			{ href: '/rules', label: 'Voting rules', icon: Scale },
			{ href: '/privacy', label: 'Privacy', icon: ShieldCheck }
		]
	]);
	const row = 'active:bg-muted flex min-h-14 w-full items-center gap-3.5 px-4 text-left text-base font-medium transition-colors';
</script>

{#snippet mark(Icon: typeof Bell)}<span class="bg-primary/10 text-primary flex size-9 shrink-0 items-center justify-center rounded-[0.7rem]"><Icon class="size-4.5" aria-hidden="true" /></span>{/snippet}

<div class="space-y-4">
	<a href="/u/{me.person.handle}" class="panel active:bg-muted flex items-center gap-4 p-4 transition-colors">
		<Avatar person={me.person} class="size-18 text-2xl" />
		<span class="min-w-0 flex-1">
			<span class="flex items-center gap-1.5 text-xl leading-tight font-bold"><span class="truncate">{me.person.name}</span>{#if me.person.verified}<Verified pioneer={me.person.pioneer} ceo={me.person.ceo} class="size-5" />{/if}</span>
			<span class="text-muted-foreground block truncate">@{me.person.handle}</span>
			<span class="text-primary mt-1 block text-sm font-semibold">See your public profile</span>
		</span>
		<ChevronRight class="text-muted-foreground size-5 shrink-0" aria-hidden="true" />
	</a>
	{#each groups as links, i (i)}
		<ul class="panel divide-y overflow-hidden">
			{#each links as { href, label, icon, count, quiet } (href)}
				<li><a {href} class={row}>{@render mark(icon)}<span class="flex-1">{label}</span>{#if count}<span class="num text-sm font-semibold {quiet ? 'text-muted-foreground' : 'bg-primary text-primary-foreground rounded-full px-2.5 py-0.5'}">{count}</span>{/if}<ChevronRight class="text-muted-foreground size-4.5" aria-hidden="true" /></a></li>
			{/each}
			{#if i === 2}
				<li class={row}>{@render mark(SunMoon)}<span class="flex-1">Appearance</span><ThemeToggle /></li>
				{#if install.possible}<li><button type="button" class={row} onclick={startInstall}>{@render mark(Smartphone)}Install the app</button></li>{/if}
			{/if}
		</ul>
	{/each}
	<form method="POST" action="/sign-out" use:enhance class="panel overflow-hidden"><button class="{row} text-destructive justify-center font-semibold"><LogOut class="size-4.5" aria-hidden="true" />Sign out</button></form>
</div>
