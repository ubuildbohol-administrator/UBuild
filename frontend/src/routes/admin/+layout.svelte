<script lang="ts">
	import SideNav from '#lib/components/SideNav.svelte';

	let { data, children } = $props();
	const admin = $derived(data.me.role === 'administrator');
	const links = $derived([
		{ href: '/admin', label: 'Overview' },
		{ href: '/admin/projects', label: 'Projects' },
		{ href: '/admin/content', label: 'Comments and reviews' },
		{ href: '/admin/reports', label: 'Reports' },
		...(admin
			? [
					{ href: '/admin/blog', label: 'Blog' },
					{ href: '/admin/users', label: 'Users' },
					{ href: '/admin/taxonomy/departments', label: 'Departments' },
					{ href: '/admin/taxonomy/categories', label: 'Categories' },
					{ href: '/admin/taxonomy/tags', label: 'Tags' },
					{ href: '/admin/audit', label: 'Audit log' }
				]
			: [])
	]);
</script>

<svelte:head><meta name="robots" content="noindex" /></svelte:head>
<SideNav title="Administration" {links}>{@render children()}</SideNav>
