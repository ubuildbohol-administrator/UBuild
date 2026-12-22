<script lang="ts">
	import IdCard from '@lucide/svelte/icons/id-card';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import UserRound from '@lucide/svelte/icons/user-round';
	import SideNav from '#lib/components/SideNav.svelte';

	let { children } = $props();
	const links = [
		{ href: '/settings', label: 'Public profile', icon: UserRound },
		{ href: '/settings/identity', label: 'Personal details', icon: IdCard },
		{ href: '/settings/account', label: 'Account and security', icon: ShieldCheck }
	];
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Settings" {links} back tab>{@render children()}</SideNav>
