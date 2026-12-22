<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit } from '#lib/form.ts';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import PasswordInput from '#lib/components/PasswordInput.svelte';
	import IdentityFields from '#lib/components/IdentityFields.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import type { FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	const errors = $derived(form?.fields ?? {});
	let busy = $state(false);
</script>

<svelte:head><title>Register | UBuild</title></svelte:head>
{#if form?.success}
	<AuthCard title="Almost done" text={form.message}><Button href="/sign-in">Go to sign in</Button></AuthCard>
{:else}
	<AuthCard title="Create your account" text="For students and alumni of the University of Bohol. We check every affiliation before an account can publish or vote." message={form?.message}>
		<form method="POST" class="space-y-6" use:enhance={submit({ busy: (b) => (busy = b), quiet: true })}>
			<IdentityFields values={form?.values ?? {}} {errors} departments={data.departments} />
			<div class="grid gap-4 border-t pt-6 sm:grid-cols-2">
				<Field id="email" label="Email" error={errors.email} class="sm:col-span-2">{#snippet children(c)}<input {...c} name="email" type="email" autocomplete="email" required class="field-input" defaultValue={form?.values?.email ?? ''} />{/snippet}</Field>
				<Field id="password" label="Password" hint="At least 10 characters, with letters and numbers." error={errors.password}>{#snippet children(c)}<PasswordInput {...c} name="password" autocomplete="new-password" required minlength={10} maxlength={72} />{/snippet}</Field>
				<Field id="confirm" label="Repeat password" error={errors.confirm}>{#snippet children(c)}<PasswordInput {...c} name="confirm" autocomplete="new-password" required />{/snippet}</Field>
			</div>
			<div>
				<label class="flex items-start gap-2.5 text-sm">
					<input type="checkbox" name="consent" required class="accent-primary mt-0.5 size-4 shrink-0" aria-invalid={errors.consent ? 'true' : undefined} />
					<span>I agree that UBuild uses these details to verify my affiliation, as described in the <a class="link" href="/privacy" target="_blank">privacy notice</a>. My birthdate, phone number and student ID are never shown publicly.</span>
				</label>
				{#if errors.consent}<p class="text-destructive mt-1 text-sm font-medium">{errors.consent}</p>{/if}
			</div>
			<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Creating your account…' : 'Create account'}</Button>
		</form>
		<p class="mt-5 text-sm">Already registered? <a class="link" href="/sign-in">Sign in</a></p>
	</AuthCard>
{/if}
