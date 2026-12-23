<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import CreatorCard from '#lib/components/CreatorCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { AFFILIATION, date, ROLE, VERIFICATION } from '#lib/format.ts';
	import { submit } from '#lib/form.ts';

	let { data } = $props();
	const user = $derived(data.user);
	const self = $derived(user.person.id === data.me.person.id);
	const details = $derived([
		['First name', user.first_name],
		['Middle name', user.middle_name ?? 'None'],
		['Surname', user.surname],
		['Student ID', user.student_id ?? 'Released'],
		['Birthdate', date(user.birthdate)],
		['Phone', user.phone],
		['Affiliation', AFFILIATION[user.person.affiliation] ?? user.person.affiliation],
		['Department', user.person.department.name],
		['Email', `${user.email ?? 'None'}${user.email_confirmed ? ' (confirmed)' : ' (not confirmed)'}`],
		['Registered', date(user.created_at)]
	]);
</script>

<svelte:head><title>{user.person.name} | UBuild</title></svelte:head>
<div class="max-w-3xl space-y-6">
	<a class="link text-sm" href="/admin/users">All users</a>
	<div class="flex flex-wrap items-center gap-3"><h1>{user.person.name}</h1><StateBadge state={user.verification_status} label={VERIFICATION[user.verification_status] ?? ''} />{#if user.suspended}<StateBadge state="suspended" label="Suspended" />{/if}</div>
	<CreatorCard person={user.person} role={ROLE[user.role]} />
	<section aria-labelledby="details">
		<h2 id="details">Registration details</h2>
		<p class="text-muted-foreground mt-1 mb-3 text-sm">Private. Opening this page was recorded in the audit log.</p>
		<dl class="blocks sm:grid-cols-2">{#each details as [label, value] (label)}<div class="!py-2.5"><dt class="text-muted-foreground text-xs">{label}</dt><dd class="font-semibold">{value}</dd></div>{/each}</dl>
	</section>
	{#if user.verification_note}<p><strong>Note on verification:</strong> {user.verification_note}</p>{/if}
	{#if user.suspension_reason}<p><strong>Reason for suspension:</strong> {user.suspension_reason}</p>{/if}

	{#if data.me.owner}
		<section aria-labelledby="founder-title" class="space-y-3">
			<div><h2 id="founder-title">Founder badge</h2><p class="text-muted-foreground mt-1 text-sm">For the people who started UBuild. It shows on their public profile. All other badges are earned automatically.</p></div>
			<form method="POST" action="?/founder" use:enhance={submit({ success: user.founder ? 'Founder badge removed.' : 'Founder badge given.' })}>
				{#if !user.founder}<input type="hidden" name="founder" value="yes" />{/if}
				<Button type="submit" variant="outline" size="sm">{user.founder ? 'Remove Founder badge' : 'Give Founder badge'}</Button>
			</form>
		</section>
	{/if}
	{#if !self}
		<section aria-labelledby="affiliation-title" class="space-y-3">
			<h2 id="affiliation-title">Affiliation</h2>
			<div class="flex flex-wrap gap-2">
				{#if user.verification_status !== 'verified'}<form method="POST" action="?/verify" use:enhance={submit({ success: 'Verified.' })}><Button type="submit" size="sm">Verify</Button></form>{/if}
				{#if user.verification_status !== 'rejected'}
					<ConfirmForm action="?/reject" trigger="Reject" title="Reject this affiliation?" text="The person sees your reason and can correct their details." confirm="Reject" success="Rejected." danger>
						<Field id="note" label="Reason">{#snippet children(c)}<textarea {...c} name="note" required rows="3" maxlength="500" class="field-input"></textarea>{/snippet}</Field>
						<label class="flex items-start gap-2 text-sm"><input type="checkbox" name="release_student_id" class="accent-primary mt-0.5 size-4" />Free the student ID, because it belongs to someone else</label>
					</ConfirmForm>
				{/if}
			</div>
		</section>
		{#if data.me.owner}
			<section aria-labelledby="role-title" class="space-y-3">
				<h2 id="role-title">Role</h2>
				<form method="POST" action="?/role" class="flex flex-wrap gap-2" use:enhance={submit({ success: 'Role changed.' })}>
					<select name="role" aria-label="Role" value={user.role} class="field-input !w-48">{#each Object.entries(ROLE) as [value, label] (value)}<option {value}>{label}</option>{/each}</select>
					<Button type="submit" variant="outline" class="h-10">Change role</Button>
				</form>
			</section>
		{/if}
		<section aria-labelledby="access-title" class="space-y-3">
			<h2 id="access-title">Access</h2>
			<div class="flex flex-wrap gap-2">
				{#if user.suspended}<form method="POST" action="?/reinstate" use:enhance={submit({ success: 'Account reinstated.' })}><Button type="submit" variant="outline" size="sm">Reinstate account</Button></form>
				{:else}
					<ConfirmForm action="?/suspend" trigger="Suspend account" title="Suspend this account?" text="They cannot publish, vote or review, and their votes and stars stop counting until you reinstate them." confirm="Suspend" success="Account suspended." danger>
						<Field id="reason" label="Reason">{#snippet children(c)}<textarea {...c} name="reason" required rows="3" maxlength="500" class="field-input"></textarea>{/snippet}</Field>
					</ConfirmForm>
				{/if}
				{#if data.wants_deletion && data.me.owner}<ConfirmForm action="?/delete" trigger="Delete account" title="Delete this account for good?" text="This person asked for it. Their details, votes, reviews and own projects are removed. Team projects pass to another contributor. This cannot be undone." confirm="Delete account" success="Account deleted." danger />{/if}
			</div>
		</section>
	{/if}
</div>
