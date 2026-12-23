<script lang="ts">
	import { ask } from '#lib/ask.svelte.ts';
	import { refreshAll } from '$app/navigation';
	import { messageOf, request } from '#lib/client.ts';
	import { toast } from '#lib/toast.svelte.ts';
	import type { Member, Person, ProjectEditor } from '#lib/types.ts';
	import CreatorCard from './CreatorCard.svelte';
	import Field from './Field.svelte';
	import StateBadge from './StateBadge.svelte';
	import { Button } from './ui/button/index.ts';

	let { editor }: { editor: ProjectEditor } = $props();
	const manage = $derived(editor.is_owner && editor.state !== 'archived');
	let q = $state('');
	let found = $state<Person[]>();
	let chosen = $state<Person>();
	let role = $state('');
	let canEdit = $state(false);
	let busy = $state(false);
	let timer: ReturnType<typeof setTimeout>;
	let control: AbortController | undefined;

	function search() {
		clearTimeout(timer);
		control?.abort();
		if (q.trim().length < 2) return void (found = undefined);
		timer = setTimeout(async () => {
			control = new AbortController();
			const result = await request<Person[]>('GET', `/users?q=${encodeURIComponent(q.trim())}`, undefined, control.signal).catch(() => null);
			if (result) found = result.data.filter((p) => !editor.members.some((m) => m.person.id === p.id));
		}, 250);
	}
	async function run(work: () => Promise<unknown>, done: string) {
		busy = true;
		try {
			await work();
			toast(done);
			await refreshAll();
			return true;
		} catch (error) {
			toast(messageOf(error), 'error');
			return false;
		} finally {
			busy = false;
		}
	}
	async function invite(event: SubmitEvent) {
		event.preventDefault();
		if (!chosen) return;
		const { handle, name } = chosen;
		if (await run(() => request('POST', `/projects/${editor.id}/members`, { handle, role_title: role, can_edit: canEdit }), `Invitation sent to ${name}.`)) {
			chosen = undefined;
			q = role = '';
			found = undefined;
			canEdit = false;
		}
	}
	const update = (member: Member, patch: Partial<Member>) => run(() => request('PUT', `/members/${member.id}`, { role_title: member.role_title, can_edit: member.can_edit, ...patch }), 'Team updated.');
	const remove = async (member: Member) =>
		(await ask({ title: `Remove ${member.person.name}?`, text: 'You can invite them again later.', confirm: 'Remove', danger: true })) &&
		run(() => request('DELETE', `/members/${member.id}`), 'Removed from the team.');
</script>

<section class="panel p-4 sm:p-6" aria-labelledby="team">
	<h2 id="team">Team</h2>
	<p class="text-muted-foreground mt-1 text-sm">People appear on the project after they accept. Team changes do not need a review.</p>
	<ul class="mt-4 divide-y">
		{#each editor.members as member (member.id)}
			{const owner = $derived(member.person.id === editor.owner.id)}
			<li class="space-y-2 py-3">
				<CreatorCard person={member.person} role={member.role_title} />
				{#if manage}
					<div class="flex flex-wrap items-center gap-3 pl-13 text-sm">
						{#if member.status === 'invited'}<StateBadge state="pending" label="Invitation sent" />{/if}
						<label class="flex items-center gap-2">Role <input value={member.role_title} maxlength="60" required class="field-input !min-h-8 !w-44 !py-1" disabled={busy} onchange={(e) => update(member, { role_title: e.currentTarget.value })} /></label>
						{#if !owner}
							<label class="flex items-center gap-2"><input type="checkbox" checked={member.can_edit} disabled={busy} onchange={(e) => update(member, { can_edit: e.currentTarget.checked })} class="accent-primary size-4" />Can edit</label>
							<Button variant="ghost" size="sm" class="text-destructive" disabled={busy} onclick={() => remove(member)}>{member.status === 'invited' ? 'Cancel invitation' : 'Remove'}</Button>
						{/if}
					</div>
				{/if}
			</li>
		{/each}
	</ul>
	{#if manage}
		<form class="mt-2 space-y-4 border-t pt-4" onsubmit={invite}>
			{#if chosen}
				<div class="flex items-center gap-3"><div class="flex-1"><CreatorCard person={chosen} /></div><Button variant="ghost" size="sm" onclick={() => (chosen = undefined)}>Change</Button></div>
				<div class="flex flex-wrap items-end gap-4">
					<Field id="role" label="Role on the project">{#snippet children(c)}<input {...c} bind:value={role} required maxlength="60" placeholder="Hardware designer" class="field-input" />{/snippet}</Field>
					<label class="flex h-10 items-center gap-2 text-sm"><input type="checkbox" bind:checked={canEdit} class="accent-primary size-4" />Can edit the project</label>
					<Button type="submit" class="h-10" aria-busy={busy} disabled={busy || !role.trim()}>Send invitation</Button>
				</div>
			{:else}
				<Field id="invite" label="Invite a contributor" hint="Search by name. Only verified members can be invited.">{#snippet children(c)}<input {...c} type="search" bind:value={q} oninput={search} autocomplete="off" maxlength="60" class="field-input" />{/snippet}</Field>
				{#if found}
					<ul class="divide-y rounded-md border" aria-label="People found">
						{#each found as person (person.id)}<li class="flex items-center gap-3 p-2.5"><div class="min-w-0 flex-1"><CreatorCard {person} /></div><Button variant="outline" size="sm" onclick={() => (chosen = person)}>Choose<span class="sr-only"> {person.name}</span></Button></li>
						{:else}<li class="text-muted-foreground p-3 text-sm">No verified member with that name.</li>{/each}
					</ul>
				{/if}
			{/if}
		</form>
	{/if}
</section>
