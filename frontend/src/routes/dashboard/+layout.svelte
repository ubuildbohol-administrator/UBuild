<script lang="ts">
	import SideNav from '#lib/components/SideNav.svelte';

	let { data, children } = $props();
	const links = $derived([
		{ href: '/dashboard', label: 'Overview' },
		{ href: '/dashboard/projects', label: 'My projects' },
		{ href: '/dashboard/invitations', label: 'Invitations', count: data.me.invitations },
		{ href: '/dashboard/bookmarks', label: 'Bookmarks' },
		{ href: '/dashboard/notifications', label: 'Notifications', count: data.me.unread },
		{ href: '/settings', label: 'Account settings' }
	]);
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Dashboard" {links}>{@render children()}</SideNav>
