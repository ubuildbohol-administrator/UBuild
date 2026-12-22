<script lang="ts">
	import { enhance } from '$app/forms';
	import IdentityFields from '#lib/components/IdentityFields.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { VERIFICATION } from '#lib/format.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
</script>

<svelte:head><title>Personal details | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-6">
	<div>
		<div class="flex items-center gap-3"><h1>Personal details</h1><StateBadge state={data.me.verification_status} label={VERIFICATION[data.me.verification_status] ?? ''} /></div>
		<p class="text-muted-foreground mt-1">Your birthdate, phone number and student ID are private. Only you and administrators can see them.</p>
	</div>
	{#if data.me.verification_note && data.me.verification_status === 'rejected'}<p class="panel border-l-destructive border-l-4 p-4"><strong>Why it was not verified:</strong> {data.me.verification_note}</p>{/if}
	{#if data.me.verification_status === 'verified'}<p class="panel border-l-warning border-l-4 p-4">Changing your name, student ID, department, birthdate or affiliation means an administrator has to verify you again. Until then you cannot publish, vote or comment.</p>{/if}
	<form method="POST" class="space-y-5" use:enhance={submit({ busy: (b) => (busy = b), success: 'Details saved.' })}>
		<IdentityFields values={{ ...data.identity, ...form?.values }} errors={form?.fields ?? {}} departments={data.departments} />
		<Button type="submit" disabled={busy}>Save details</Button>
	</form>
</div>
