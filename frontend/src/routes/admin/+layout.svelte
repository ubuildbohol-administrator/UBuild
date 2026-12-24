<script lang="ts">
	import Building2 from '@lucide/svelte/icons/building-2';
	import ClipboardCheck from '@lucide/svelte/icons/clipboard-check';
	import Flag from '@lucide/svelte/icons/flag';
	import FolderOpen from '@lucide/svelte/icons/folder-open';
	import House from '@lucide/svelte/icons/house';
	import IdCard from '@lucide/svelte/icons/id-card';
	import Landmark from '@lucide/svelte/icons/landmark';
	import Palette from '@lucide/svelte/icons/palette';
	import Sticker from '@lucide/svelte/icons/sticker';
	import Wrench from '@lucide/svelte/icons/wrench';
	import MessageSquare from '@lucide/svelte/icons/message-square';
	import Newspaper from '@lucide/svelte/icons/newspaper';
	import ScrollText from '@lucide/svelte/icons/scroll-text';
	import Shapes from '@lucide/svelte/icons/shapes';
	import Tag from '@lucide/svelte/icons/tag';
	import UsersRound from '@lucide/svelte/icons/users-round';
	import SideNav from '#lib/components/SideNav.svelte';

	let { data, children } = $props();
	const admin = $derived(data.me.role === 'administrator');
	const links = $derived([
		{ href: '/admin', label: 'Overview', icon: House },
		{ href: '/admin/review', label: 'Review', icon: ClipboardCheck, count: data.overview.pending_projects },
		{ href: '/admin/projects', label: 'Projects', icon: FolderOpen },
		{ href: '/admin/content', label: 'Reviews', icon: MessageSquare },
		{ href: '/admin/reports', label: 'Reports', icon: Flag },
		...(admin
			? [
					{ href: '/admin/blog', label: 'Blog', icon: Newspaper },
					{ href: '/admin/users', label: 'Users', icon: UsersRound, count: data.overview.pending_users },
					{ href: '/admin/cards', label: 'Card requests', icon: IdCard, count: data.overview.card_requests },
					{ href: '/admin/stickers', label: 'Stickers', icon: Sticker }
				]
			: []),
		...(data.me.owner
			? [
					{ href: '/admin/senators', label: 'Senators', icon: Landmark },
					{ href: '/admin/taxonomy/departments', label: 'Departments', icon: Building2 },
					{ href: '/admin/taxonomy/categories', label: 'Categories', icon: Shapes },
					{ href: '/admin/taxonomy/tags', label: 'Tags', icon: Tag },
					{ href: '/admin/themes', label: 'Themes', icon: Palette },
					{ href: '/admin/maintenance', label: 'Maintenance', icon: Wrench },
					{ href: '/admin/audit', label: 'Audit log', icon: ScrollText }
				]
			: [])
	]);
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Administration" {links} back>{@render children()}</SideNav>
