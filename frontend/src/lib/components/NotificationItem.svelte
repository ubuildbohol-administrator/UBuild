<script lang="ts">
	import Bell from '@lucide/svelte/icons/bell';
	import Landmark from '@lucide/svelte/icons/landmark';
	import IdCard from '@lucide/svelte/icons/id-card';
	import ShieldCheck from '@lucide/svelte/icons/shield-check';
	import { ago, dateTime } from '#lib/format.ts';
	import type { Notification } from '#lib/types.ts';
	import Avatar from './Avatar.svelte';
	import ProjectTile from './ProjectTile.svelte';
	import Verified from './Verified.svelte';

	let { item, onopen }: { item: Notification; onopen?: () => void } = $props();

	const who = $derived(item.actor?.name ?? 'Someone');
	// What a person did shows the person; news about a project shows the project.
	const person = $derived(['review', 'comment', 'reply', 'invitation', 'invitation_accepted', 'card_request', 'signup'].includes(item.kind) ? item.actor : null);
	const Icon = $derived(item.kind === 'verification' ? ShieldCheck : item.kind === 'card_ready' ? IdCard : item.kind === 'senator' ? Landmark : Bell);
	const title = $derived(item.title ?? 'your project');
	const project = $derived(item.slug ? `/projects/${item.slug}` : undefined);
	const view = $derived.by((): [string, string] => {
		switch (item.kind) {
			case 'project_approved':
				return [`${title} was approved and is now public.`, project ?? '/dashboard/projects'];
			case 'project_rejected':
				return [`${title} needs changes before it can be published.`, item.project_id ? `/dashboard/projects/${item.project_id}` : '/dashboard/projects'];
			case 'submission':
				return [`${title} is waiting for review.`, item.project_id ? `/admin/projects/${item.project_id}` : '/admin/review'];
			// Older notices only; reviews replaced comments.
			case 'comment':
				return [`${who} commented on ${title}.`, project ?? '/dashboard/projects'];
			case 'reply':
				return [`${who} replied to your comment on ${title}.`, project ?? '/dashboard/notifications'];
			case 'review':
				return [`${who} rated ${title}.`, `${project ?? '/dashboard/projects'}#reviews`];
			case 'invitation':
				return [`${who} invited you to join ${title}.`, '/dashboard/invitations'];
			case 'invitation_accepted':
				return [`${who} joined ${title}.`, item.project_id ? `/dashboard/projects/${item.project_id}` : '/dashboard/projects'];
			case 'leaderboard':
				return [`${title} finished the week in place ${item.rank}. Congratulations!`, '/leaderboard/archive'];
			case 'verification':
				return item.approved ? ['Your university affiliation is verified. You can now publish, vote and review.', '/dashboard'] : [`Your affiliation could not be verified${item.note ? `: ${item.note}` : '.'}`, '/settings/identity?edit'];
			case 'card_request':
				return [`${who} requested a printed card.`, '/admin/cards'];
			case 'signup':
				return [`${who} is waiting to be verified.`, item.actor ? `/admin/users/${item.actor.id}` : '/admin/users?status=pending'];
			case 'senator':
				return ['You are now a UBuild senator. Vote for the project on the Spotlight billboard.', '/dashboard/senate'];
			case 'card_ready':
				return ['Your printed card is ready. You pay ₱100 when you receive it.', '/dashboard/id'];
			case 'badge':
				return [item.approved ? 'Your free verified badge is ready to claim.' : 'You are one of the first 20 members. Publish one project to claim a free verified badge.', '/settings/badge'];
			default:
				return ['You have a new notification.', '/dashboard/notifications'];
		}
	});
</script>

<a href={view[1]} onclick={onopen} class="hover:bg-muted/60 flex items-center gap-3 px-4 py-3 text-sm transition-colors">
	{#if person}<Avatar {person} class="size-10 text-xs" />
	{:else if item.icon}<ProjectTile project={item.icon} draft={!item.slug} class="size-10" />
	{:else if item.kind === 'badge'}<Verified pioneer class="size-10" />
	{:else}<span class="bg-muted text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-full"><Icon class="size-5" aria-hidden="true" /></span>{/if}
	<span class="min-w-0 flex-1"><span class="block break-words {item.read ? '' : 'font-semibold'}">{view[0]}</span><time datetime={item.created_at} title={dateTime(item.created_at)} class="text-muted-foreground">{ago(item.created_at)}</time></span>
	{#if !item.read}<span class="bg-primary size-2 shrink-0 rounded-full"><span class="sr-only">Unread</span></span>{/if}
</a>
