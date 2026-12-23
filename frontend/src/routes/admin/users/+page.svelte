<script lang="ts">
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import Avatar from '#lib/components/Avatar.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import Verified from '#lib/components/Verified.svelte';
	import { AFFILIATION, date, plural, ROLE, VERIFICATION } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Users | UBuild</title></svelte:head>
<div class="space-y-5">
	<div class="flex items-baseline justify-between gap-3"><h1>Users</h1><p class="text-muted-foreground num text-sm" role="status">{plural(data.paging.total, 'person', 'people')}</p></div>
	<ListFilter options={[['', 'Everyone'], ['pending', 'To verify'], ['verified', 'Verified'], ['rejected', 'Rejected'], ['suspended', 'Suspended'], ['deletion', 'Deletion requested']]} search="Search by name" />
	{#if data.users.length}
		<ul class="panel divide-y" aria-label="Users">
			{#each data.users as user (user.person.id)}
				{const person = $derived(user.person)}
				<li class="group hover:bg-muted/50 relative grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-x-4 gap-y-3 px-5 py-4 first:rounded-t-[inherit] last:rounded-b-[inherit] xl:grid-cols-[auto_minmax(0,1.2fr)_minmax(0,1fr)_9rem_7rem_auto]">
					<Avatar {person} class="size-11 text-sm" />
					<div class="min-w-0">
						<div class="flex items-center gap-1.5">
							<a href="/admin/users/{person.id}" class="truncate font-semibold after:absolute after:inset-0">{person.name}</a>
							{#if person.verified}<Verified pioneer={person.pioneer} ceo={person.ceo} class="size-4.5" />{/if}
						</div>
						<p class="text-muted-foreground truncate text-sm">{user.role === 'member' ? `@${person.handle}` : ROLE[user.role]}</p>
					</div>
					<ChevronRight class="text-muted-foreground size-5 transition-transform group-hover:translate-x-0.5 xl:order-last" aria-hidden="true" />
					<div class="col-span-2 col-start-2 min-w-0 text-sm xl:col-span-1 xl:col-start-auto">
						<p class="truncate font-medium">{AFFILIATION[person.affiliation] ?? person.affiliation}</p>
						<p class="text-muted-foreground truncate">{person.department.name}</p>
					</div>
					<div class="col-span-2 col-start-2 flex flex-wrap items-center gap-1.5 xl:col-span-1 xl:col-start-auto">
						<StateBadge state={user.verification_status} label={VERIFICATION[user.verification_status] ?? ''} />{#if user.suspended}<StateBadge state="suspended" label="Suspended" />{/if}{#if user.deletion_requested}<StateBadge state="pending" label="Wants deletion" />{/if}
						<span class="num text-muted-foreground ml-auto text-sm xl:hidden">Joined {date(user.created_at)}</span>
					</div>
					<p class="num text-sm whitespace-nowrap max-xl:hidden"><span class="text-muted-foreground block">Joined</span>{date(user.created_at)}</p>
				</li>
			{/each}
		</ul>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="Nobody here" text="Try another name or another filter." />{/if}
</div>
