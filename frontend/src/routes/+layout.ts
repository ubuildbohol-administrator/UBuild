import type { LayoutLoad } from './$types';

// Visitors never open these menus, so they should not wait for them.
export const load: LayoutLoad = async ({ data }) => ({
	...data,
	Account: data.me ? (await import('#lib/components/AccountMenus.svelte')).default : null
});
