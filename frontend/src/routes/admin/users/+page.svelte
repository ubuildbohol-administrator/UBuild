<script lang="ts">
	import Avatar from '#lib/components/Avatar.svelte';
	import EmptyState from '#lib/components/EmptyState.svelte';
	import ListFilter from '#lib/components/ListFilter.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { AFFILIATION, date, ROLE, VERIFICATION } from '#lib/format.ts';

	let { data } = $props();
</script>

<svelte:head><title>Users | UBuild</title></svelte:head>
<div class="space-y-5">
	<h1>Users</h1>
	<ListFilter options={[['', 'Everyone'], ['pending', 'To verify'], ['verified', 'Verified'], ['rejected', 'Rejected'], ['suspended', 'Suspended'], ['deletion', 'Deletion requested']]} search="Search by name" />
	{#if data.users.length}
		<div class="table-wrap" tabindex="0" role="region" aria-label="Users">
			<table class="data-table">
				<thead><tr><th scope="col">Name</th><th scope="col">Department</th><th scope="col">Affiliation</th><th scope="col">State</th><th scope="col">Joined</th></tr></thead>
				<tbody>
					{#each data.users as user (user.person.id)}
						<tr>
							<td><a class="flex items-center gap-2 font-semibold hover:underline" href="/admin/users/{user.person.id}"><Avatar person={user.person} class="size-7 text-[0.625rem]" />{user.person.name}</a>{#if user.role !== 'member'}<span class="text-muted-foreground text-sm">{ROLE[user.role]}</span>{/if}</td>
							<td title={user.person.department.name}>{user.person.department.abbr}</td>
							<td>{AFFILIATION[user.person.affiliation] ?? user.person.affiliation}</td>
							<td><span class="flex flex-wrap gap-1"><StateBadge state={user.verification_status} label={VERIFICATION[user.verification_status] ?? ''} />{#if user.suspended}<StateBadge state="suspended" label="Suspended" />{/if}{#if user.deletion_requested}<StateBadge state="pending" label="Wants deletion" />{/if}</span></td>
							<td class="num whitespace-nowrap">{date(user.created_at)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination meta={data.paging} />
	{:else}<EmptyState title="Nobody here" />{/if}
</div>
