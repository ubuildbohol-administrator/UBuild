<script lang="ts">
	import BadgeCheck from '@lucide/svelte/icons/badge-check';
	import IdCard from '@lucide/svelte/icons/id-card';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import UserRound from '@lucide/svelte/icons/user-round';
	import SideNav from '#lib/components/SideNav.svelte';

	let { children, data } = $props();
	const links = $derived([
		{ href: '/settings', label: 'Public profile', icon: UserRound },
		{ href: '/settings/identity', label: 'Personal details', icon: IdCard },
		{ href: '/settings/account', label: 'Account and security', icon: ShieldCheck },
		...(data.me.badge ? [{ href: '/settings/badge', label: 'Verified badge', icon: BadgeCheck }] : [])
	]);
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Settings" {links} back tab>{@render children()}</SideNav>
