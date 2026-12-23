<script lang="ts">
	import Bell from '@lucide/svelte/icons/bell';
	import Bookmark from '@lucide/svelte/icons/bookmark';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import House from '@lucide/svelte/icons/house';
	import Landmark from '@lucide/svelte/icons/landmark';
	import QrCode from '@lucide/svelte/icons/qr-code';
	import Settings from '@lucide/svelte/icons/settings';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import UserPlus from '@lucide/svelte/icons/user-plus';
	import SideNav from '#lib/components/SideNav.svelte';

	let { data, children } = $props();
	const links = $derived([
		{ href: '/dashboard', label: 'Overview', icon: House },
		{ href: '/dashboard/projects', label: 'My projects', icon: FolderOpen },
		{ href: '/dashboard/invitations', label: 'Invitations', icon: UserPlus, count: data.me.invitations },
		{ href: '/dashboard/bookmarks', label: 'Bookmarks', icon: Bookmark },
		{ href: '/dashboard/notifications', label: 'Notifications', icon: Bell, count: data.me.unread },
		{ href: '/dashboard/id', label: 'My ID', icon: QrCode },
		...(data.me.senator ? [{ href: '/dashboard/senate', label: 'Senate', icon: Landmark }] : []),
		{ href: '/settings', label: 'Settings', icon: Settings },
		...(data.me.role === 'member' ? [] : [{ href: '/admin', label: 'Administration', icon: ShieldCheck }])
	]);
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Dashboard" {links} tab>{@render children()}</SideNav>
