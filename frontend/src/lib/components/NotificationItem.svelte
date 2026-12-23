<script lang="ts">
	import { ago, dateTime } from '#lib/format.ts';
	import type { Notification } from '#lib/types.ts';

	let { item, onopen }: { item: Notification; onopen?: () => void } = $props();

	const who = $derived(item.actor?.name ?? 'Someone');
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
			default:
				return ['You have a new notification.', '/dashboard/notifications'];
		}
	});
</script>

<a href={view[1]} onclick={onopen} class="hover:bg-muted/60 flex gap-3 px-4 py-3 text-sm transition-colors">
	<span class="mt-1.5 size-2 shrink-0 rounded-full {item.read ? '' : 'bg-primary'}">{#if !item.read}<span class="sr-only">Unread</span>{/if}</span>
	<span><span class="block {item.read ? '' : 'font-semibold'}">{view[0]}</span><time datetime={item.created_at} title={dateTime(item.created_at)} class="text-muted-foreground">{ago(item.created_at)}</time></span>
</a>
