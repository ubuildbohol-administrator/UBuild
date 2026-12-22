<script lang="ts">
	import CircleQuestionMark from '@lucide/svelte/icons/circle-question-mark';
	import Pencil from '@lucide/svelte/icons/pencil';
	import { enhance } from '$app/forms';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import IdentityFields from '#lib/components/IdentityFields.svelte';
	import StateBadge from '#lib/components/StateBadge.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { VERIFICATION } from '#lib/format.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const LOCKED = '/settings/identity';
	// Kept in the address, so the Edit button also works before scripts load.
	const editing = $derived(page.url.searchParams.has('edit'));
	const form = $derived(editing ? (raw as FormResult) : null);
	const verified = $derived(data.me.verification_status === 'verified');
	let busy = $state(false);
	let help = $state(false);
</script>

<svelte:window onkeydown={help ? (event) => event.key === 'Escape' && (help = false) : undefined} />
<svelte:head><title>Personal details | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-6" data-sveltekit-reset="off">
	<div>
		<div class="relative flex min-h-10 flex-wrap items-center gap-x-3 gap-y-2">
			<h1>Personal details</h1>
			<StateBadge state={data.me.verification_status} label={VERIFICATION[data.me.verification_status] ?? ''} />
			{#if verified}
				<span role="presentation" onpointerenter={(e) => e.pointerType === 'mouse' && (help = true)} onpointerleave={(e) => e.pointerType === 'mouse' && (help = false)}>
					<button type="button" class="text-muted-foreground hover:text-primary flex size-8 items-center justify-center rounded-full transition-colors" aria-label="What happens when I change something?" aria-describedby="change-help" onclick={() => (help = true)} onfocus={() => (help = true)} onblur={() => (help = false)}><CircleQuestionMark class="size-5" aria-hidden="true" /></button>
					<span id="change-help" role="tooltip" class="bg-popover text-popover-foreground absolute top-full left-0 z-20 w-full max-w-sm rounded-lg border p-4 text-sm shadow-xl transition-[opacity,visibility] duration-150 {help ? 'visible opacity-100' : 'invisible opacity-0'}">Changing your name, student ID, department, birthdate or affiliation means an administrator has to verify you again. Until then you cannot publish, vote or comment.</span>
				</span>
			{/if}
			{#if !editing}<Button href="?edit" variant="outline" class="ml-auto"><Pencil aria-hidden="true" />Edit</Button>{/if}
		</div>
		<p class="text-muted-foreground mt-1">Your birthdate, phone number and student ID are private. Only you and administrators can see them.</p>
	</div>
	{#if data.me.verification_note && data.me.verification_status === 'rejected'}<p class="panel p-4"><strong class="text-destructive">Why it was not verified:</strong> {data.me.verification_note}</p>{/if}
	<form method="POST" class="panel space-y-5 p-5 ring-2 transition-shadow sm:p-6 {editing ? 'ring-primary/45' : 'ring-transparent'}" use:enhance={submit({ busy: (b) => (busy = b), success: 'Details saved.', done: () => goto(LOCKED, { reset: false }) })}>
		<!-- Made anew on every switch, so Cancel puts the saved details back. -->
		{#key editing}
			<fieldset disabled={!editing} class="min-w-0" {@attach (el: HTMLFieldSetElement) => { if (editing) el.querySelector('input')?.focus(); }}>
				<legend class="sr-only">Personal details{editing ? '' : ', locked. Choose Edit to change them.'}</legend>
				<IdentityFields values={{ ...data.identity, ...form?.values }} errors={form?.fields ?? {}} departments={data.departments} />
			</fieldset>
		{/key}
		{#if editing}
			<div class="flex flex-wrap items-center gap-2">
				<Button type="submit" disabled={busy}>Save details</Button>
				<Button href={LOCKED} variant="ghost">Cancel</Button>
				{#if verified}<p class="text-muted-foreground text-sm sm:ml-auto">Most changes need a new check.</p>{/if}
			</div>
		{/if}
	</form>
</div>
