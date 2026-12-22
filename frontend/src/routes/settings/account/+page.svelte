<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import Field from '#lib/components/Field.svelte';
	import NewPasswordFields from '#lib/components/NewPasswordFields.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const errors = $derived((raw as FormResult)?.fields ?? {});
	let busy = $state(false);
	const KINDS = [
		['project_approved', 'A project of yours is approved'],
		['project_rejected', 'A project of yours needs changes'],
		['comment', 'Someone comments on your project'],
		['reply', 'Someone replies to your comment'],
		['review', 'Someone reviews your project'],
		['invitation', 'Someone invites you to a project'],
		['invitation_accepted', 'Someone accepts your invitation'],
		['leaderboard', 'Your project places on the weekly leaderboard']
	];
</script>

<svelte:head><title>Account | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-10">
	<div><h1>Account</h1><p class="text-muted-foreground mt-1">You sign in with {data.email}.</p></div>
	<section aria-labelledby="password-title">
		<h2 id="password-title" class="mb-4">Change password</h2>
		<form method="POST" action="?/password" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), success: 'Password changed. Other devices were signed out.', reset: true })}>
			<Field id="current" label="Current password" error={errors.current}>{#snippet children(c)}<input {...c} name="current" type="password" autocomplete="current-password" required class="field-input" />{/snippet}</Field>
			<NewPasswordFields {errors} />
			<Button type="submit" disabled={busy}>Change password</Button>
		</form>
	</section>
	<section id="notifications" aria-labelledby="notifications-title">
		<h2 id="notifications-title" class="mb-4">Notify me when</h2>
		<form method="POST" action="?/notifications" class="space-y-3" use:enhance={submit({ success: 'Preferences saved.' })}>
			{#each KINDS as [kind, label] (kind)}
				<input type="hidden" name="known" value={kind} />
				<label class="flex items-center gap-2.5"><input type="checkbox" name="kind" value={kind} defaultChecked={!data.mutes.includes(kind!)} class="accent-primary size-4" />{label}</label>
			{/each}
			<Button type="submit" variant="outline">Save preferences</Button>
		</form>
	</section>
	<section aria-labelledby="deletion-title">
		<h2 id="deletion-title">Delete account</h2>
		{#if data.me.deletion_requested}
			<p class="mt-2 mb-4">You asked for your account to be deleted. An administrator will complete this. You can still change your mind.</p>
			<form method="POST" action="?/cancelDeletion" use:enhance={submit({ success: 'Deletion request withdrawn.' })}><Button type="submit" variant="outline">Keep my account</Button></form>
		{:else}
			<p class="text-muted-foreground mt-2 mb-4">Your private details, votes, reviews and own projects are removed. Team projects pass to another contributor, and your comments stay without your name.</p>
			<ConfirmForm action="?/requestDeletion" trigger="Request deletion" title="Request account deletion?" text="An administrator will delete your account. After that it cannot be restored." confirm="Request deletion" success="Your request was sent." danger>
				<Field id="reason" label="Reason" optional>{#snippet children(c)}<textarea {...c} name="reason" rows="3" maxlength="500" class="field-input"></textarea>{/snippet}</Field>
			</ConfirmForm>
		{/if}
	</section>
</div>
