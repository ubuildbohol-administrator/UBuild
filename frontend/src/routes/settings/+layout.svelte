<script lang="ts">
	import SideNav from '#lib/components/SideNav.svelte';

	let { children } = $props();
	const links = [
		{ href: '/settings', label: 'Public profile' },
		{ href: '/settings/identity', label: 'Personal details' },
		{ href: '/settings/account', label: 'Account' },
		{ href: '/dashboard', label: 'Back to dashboard' }
	];
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Settings" {links}>{@render children()}</SideNav>
