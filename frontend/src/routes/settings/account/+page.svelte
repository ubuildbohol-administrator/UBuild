<script lang="ts">
	import KeyRound from '@lucide/svelte/icons/key-round';
	import Mail from '@lucide/svelte/icons/mail';
	import MailCheck from '@lucide/svelte/icons/mail-check';
	import Monitor from '@lucide/svelte/icons/monitor';
	import Smartphone from '@lucide/svelte/icons/smartphone';
	import type { Snippet } from 'svelte';
	import { enhance } from '$app/forms';
	import CodeField from '#lib/components/CodeField.svelte';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import Field from '#lib/components/Field.svelte';
	import PasswordInput from '#lib/components/PasswordInput.svelte';
	import NewPasswordFields from '#lib/components/NewPasswordFields.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { device } from '#lib/device.ts';
	import { submit, type FormResult } from '#lib/form.ts';
	import { ago } from '#lib/format.ts';

	let { data, form: raw } = $props();
	const errors = $derived((raw as FormResult)?.fields ?? {});
	let busy = $state(false);
	// Follows the last answer from the server; Cancel closes it until the next one.
	let asking = $derived(!!((raw && 'codeSent' in raw) || errors.code));
	const others = $derived(data.sessions.filter((s) => !s.current));
	const GROUPS = $derived([
		{ label: 'Your projects', text: 'Approvals, requested changes and weekly places', kinds: ['project_approved', 'project_rejected', 'leaderboard'] },
		{ label: 'Reviews', text: 'New stars and reviews on your projects', kinds: ['review'] },
		{ label: 'Teams', text: 'Invitations, and answers to yours', kinds: ['invitation', 'invitation_accepted'] },
		...(data.me.role === 'member' ? [] : [{ label: 'Administration', text: 'Projects to review, new members and card requests', kinds: ['submission', 'signup', 'card_request'] }])
	]);
</script>

{#snippet row(Icon: typeof Monitor | null, title: string, text: string, action?: Snippet)}
	<div class="flex min-h-18 items-center gap-4 px-5 py-3.5">
		{#if Icon}<span class="bg-primary/10 text-primary flex size-10 shrink-0 items-center justify-center rounded-full"><Icon class="size-5" aria-hidden="true" /></span>{/if}
		<div class="min-w-0 flex-1"><p class="font-semibold">{title}</p><p class="text-muted-foreground text-sm">{text}</p></div>
		{@render action?.()}
	</div>
{/snippet}
{#snippet current()}
	<Field id="current" label="Current password" error={errors.current}>{#snippet children(c)}<PasswordInput {...c} name="current" autocomplete="current-password" required />{/snippet}</Field>
{/snippet}

<svelte:head><title>Account and security | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-9">
	<h1>Account and security</h1>

	<section aria-labelledby="signin-title">
		<h2 id="signin-title" class="mb-3">Signing in</h2>
		<div class="panel divide-y">
			{@render row(Mail, 'Email', data.email)}
			{#snippet password()}
				<ConfirmForm action="?/password" trigger="Change password" title="Change password" text="Every device is signed out, and you sign in with the new password." confirm="Save password">
					{@render current()}
					<NewPasswordFields {errors} />
				</ConfirmForm>
			{/snippet}
			{@render row(KeyRound, 'Password', 'Used with your email to sign in', password)}
			{#snippet twoStep()}
				{#if data.me.two_step}
					<ConfirmForm action="?/twoStepOff" trigger="Turn off" title="Turn off email codes?" text="Your password alone will be enough to sign in." confirm="Turn off" success="Email codes are off." danger>{@render current()}</ConfirmForm>
				{:else if !asking}
					<form method="POST" action="?/sendCode" use:enhance={submit({ busy: (b) => (busy = b) })}><Button type="submit" size="sm" disabled={busy}>Turn on</Button></form>
				{/if}
			{/snippet}
			<div>
				{@render row(MailCheck, 'Code by email', data.me.two_step ? 'On. We email you a code each time you sign in.' : 'Off. Ask for a code from your email after the password.', twoStep)}
				{#if asking && !data.me.two_step}
					<form method="POST" action="?/twoStepOn" class="space-y-3 px-5 pb-5 sm:pl-19" use:enhance={submit({ busy: (b) => (busy = b), success: 'Email codes are on. Other devices were signed out.' })}>
						<p class="text-sm">We sent a code to {data.email}.</p>
						<CodeField error={errors.code} />
						<div class="flex gap-2"><Button type="submit" disabled={busy}>Confirm</Button><Button variant="ghost" onclick={() => (asking = false)}>Cancel</Button></div>
					</form>
				{/if}
			</div>
		</div>
	</section>

	<section aria-labelledby="devices-title">
		<div class="mb-3 flex min-h-10 items-center justify-between gap-3">
			<h2 id="devices-title">Your devices</h2>
			{#if others.length}<ConfirmForm action="?/signOut" trigger="Sign out all others" title="Sign out all other devices?" text="Only this device stays signed in." confirm="Sign out others" success="Other devices were signed out." />{/if}
		</div>
		{#snippet list(sessions: typeof data.sessions)}
			{#each sessions as session (session.id)}
				{const it = $derived(device(session.user_agent))}
				{#snippet end()}
					{#if session.current}<span class="bg-success/12 text-success rounded-full px-3 py-1 text-xs font-semibold whitespace-nowrap">This device</span>
					{:else}<form method="POST" action="?/signOut" use:enhance={submit({ success: 'Device signed out.' })}><input type="hidden" name="id" value={session.id} /><Button type="submit" variant="outline" size="sm" aria-label="Sign out {it.name}">Sign out</Button></form>{/if}
				{/snippet}
				<li>{@render row(it.phone ? Smartphone : Monitor, it.name, session.current ? 'Active now' : `Last active ${ago(session.last_used_at)}`, end)}</li>
			{/each}
		{/snippet}
		<div class="panel divide-y">
			<ul class="divide-y">{@render list(data.sessions.slice(0, 4))}</ul>
			{#if data.sessions.length > 4}
				<details>
					<summary class="text-primary px-5 py-3 text-sm font-semibold">{data.sessions.length - 4} more</summary>
					<ul class="divide-y border-t">{@render list(data.sessions.slice(4))}</ul>
				</details>
			{/if}
		</div>
	</section>

	<section id="notifications" aria-labelledby="notifications-title">
		<h2 id="notifications-title" class="mb-3">Notifications</h2>
		<div class="panel divide-y">
			{#each GROUPS as group (group.label)}
				{const on = $derived(!group.kinds.every((k) => data.mutes.includes(k)))}
				{#snippet toggle()}
					<form method="POST" action="?/notify" use:enhance={submit()}>
						{#each group.kinds as kind (kind)}<input type="hidden" name="kind" value={kind} />{/each}
						{#if on}<input type="hidden" name="off" value="1" />{/if}
						<button type="submit" role="switch" aria-checked={on} aria-label={group.label} class="switch"></button>
					</form>
				{/snippet}
				{@render row(null, group.label, group.text, toggle)}
			{/each}
		</div>
	</section>

	<section aria-labelledby="deletion-title">
		<h2 id="deletion-title" class="mb-3">Delete account</h2>
		<div class="panel">
			{#snippet deletion()}
				{#if data.me.deletion_requested}
					<form method="POST" action="?/cancelDeletion" use:enhance={submit({ success: 'Deletion request withdrawn.' })}><Button type="submit" variant="outline" size="sm">Keep my account</Button></form>
				{:else}
					<ConfirmForm action="?/requestDeletion" trigger="Request deletion" title="Request account deletion?" text="Your private details, votes, reviews and own projects are removed. Team projects pass to another contributor, and your comments stay without your name. An administrator completes this, and it cannot be undone." confirm="Request deletion" success="Your request was sent." danger>
						<Field id="reason" label="Reason" optional>{#snippet children(c)}<textarea {...c} name="reason" rows="3" maxlength="500" class="field-input"></textarea>{/snippet}</Field>
					</ConfirmForm>
				{/if}
			{/snippet}
			{@render row(null, data.me.deletion_requested ? 'Deletion requested' : 'Leave UBuild', data.me.deletion_requested ? 'You asked for your account to be deleted. You can still change your mind.' : 'Removes your account and private details for good', deletion)}
		</div>
	</section>
</div>
