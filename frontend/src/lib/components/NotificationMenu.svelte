<script lang="ts">
	import Bell from '@lucide/svelte/icons/bell';
	import { PUBLIC_SUPABASE_PUBLISHABLE_KEY, PUBLIC_SUPABASE_URL } from '$app/env/public';
	import { invalidate } from '$app/navigation';
	import { messageOf, request } from '#lib/client.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { Me, Notification } from '#lib/types.ts';
	import NotificationItem from './NotificationItem.svelte';
	import SkeletonLoader from './SkeletonLoader.svelte';
	import { Button } from './ui/button/index.ts';
	import * as Menu from './ui/dropdown-menu/index.ts';

	let { me }: { me: Me } = $props();
	let unread = $derived(me.unread);
	let open = $state(false);
	let items = $state<Notification[]>();
	let error = $state('');
	let panel = $state<HTMLElement>();

	async function load() {
		error = '';
		try {
			items = (await request<Notification[]>('GET', '/me/notifications')).data;
		} catch (cause) {
			error = messageOf(cause);
		}
	}
	function read(id?: string) {
		unread = id ? Math.max(0, unread - 1) : 0;
		items = items?.map((n) => (!id || n.id === id ? { ...n, read: true } : n));
		request('POST', '/me/notifications/read', { id: id ?? null }).catch(() => {}); // stays unread on the next load
	}

	// The live channel only says that something arrived; the content always comes from the API.
	const userId = $derived(me.person.id);
	$effect(() => {
		const id = userId;
		let stop = () => {};
		let cancelled = false;
		(async () => {
			const { RealtimeClient } = await import('@supabase/realtime-js');
			if (cancelled) return;
			// The client asks several times while it connects; one answer serves them all.
			let asked = 0;
			let token: Promise<string>;
			const client = new RealtimeClient(`${PUBLIC_SUPABASE_URL}/realtime/v1`, {
				params: { apikey: PUBLIC_SUPABASE_PUBLISHABLE_KEY },
				accessToken: () => {
					if (Date.now() - asked > 10_000) {
						asked = Date.now();
						token = fetch('/session/token').then(async (response) => (await response.json()).token);
					}
					return token;
				}
			});
			stop = () => void client.disconnect();
			await client.setAuth();
			client
				.channel(`user:${id}`, { config: { private: true } })
				.on('broadcast', { event: 'notification' }, async ({ payload }) => {
					unread++;
					const work = payload.kind === 'submission' || payload.kind === 'signup';
					if (open || work) await load();
					const item = work && items?.find((n) => n.id === payload.id);
					if (!item) return;
					if (item.kind === 'signup') toast(`${item.actor?.name ?? 'Someone'} is waiting to be verified.`, 'success', item.actor ? `/admin/users/${item.actor.id}` : '/admin/users?status=pending');
					else toast(`${item.title} is waiting for review.`, 'success', `/admin/projects/${item.project_id}`);
					invalidate('ubuild:queue'); // the open administration page shows it too
				})
				.subscribe();
		})().catch(() => {}); // without the live channel the count updates on the next page
		return () => {
			cancelled = true;
			stop();
		};
	});
</script>

<Menu.Root bind:open onOpenChange={(value) => value && load()}>
	<Menu.Trigger>
		{#snippet child({ props })}
			<Button variant="ghost" size="icon" class="relative" {...props}>
				<Bell aria-hidden="true" />
				<span class="sr-only">Notifications{unread ? `, ${unread} unread` : ''}</span>
				{#if unread}<span class="num bg-destructive text-background absolute top-0.5 right-0.5 min-w-4 rounded-full px-1 text-center text-[0.625rem] leading-4 font-bold" aria-hidden="true">{unread > 99 ? '99+' : unread}</span>{/if}
			</Button>
		{/snippet}
	</Menu.Trigger>
	<!-- The panel takes the focus, so a tap does not draw a ring around its first button. -->
	<Menu.Content align="end" onOpenAutoFocus={(event) => { event.preventDefault(); panel?.focus(); }} class="w-[min(24rem,calc(100vw-2rem))] rounded-xl p-0 shadow-xl">
		<!-- A menu leaves on Tab; this one holds links, so Tab must walk through them. -->
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div bind:this={panel} tabindex="-1" class="outline-none" onkeydown={(event) => event.key === 'Tab' && event.stopPropagation()}>
			<div class="flex items-center justify-between border-b px-4 py-2">
				<p class="font-semibold">Notifications</p>
				{#if unread}<Button variant="link" size="sm" class="px-0" onclick={() => read()}>Mark all as read</Button>{/if}
			</div>
			<div class="max-h-[min(32rem,60dvh)] divide-y overflow-y-auto overscroll-contain">
				{#if error}<p class="p-4 text-sm" role="alert">{error}</p>
				{:else if !items}<div class="p-4"><SkeletonLoader label="Loading notifications" /></div>
				{:else}
					{#each items.slice(0, 8) as item (item.id)}<NotificationItem {item} onopen={() => { open = false; if (!item.read) read(item.id); }} />
					{:else}<p class="text-muted-foreground p-6 text-center text-sm">Nothing yet. Reviews and invitations show up here.</p>{/each}
				{/if}
			</div>
			<a href="/dashboard/notifications" onclick={() => (open = false)} class="link block border-t px-4 py-2.5 text-center text-sm">See all notifications</a>
		</div>
	</Menu.Content>
</Menu.Root>
