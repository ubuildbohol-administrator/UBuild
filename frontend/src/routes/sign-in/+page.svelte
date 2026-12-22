<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit } from '#lib/form.ts';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import PasswordInput from '#lib/components/PasswordInput.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { data, form } = $props();
	let busy = $state(false);
</script>

<svelte:head><title>Sign in | UBuild</title></svelte:head>
<AuthCard title="Sign in" text={data.changed ? 'Your password was changed. Sign in with the new one.' : 'Vote, review and publish your own work.'} message={form?.message ?? data.problem}>
	<form method="POST" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), quiet: true })}>
		<Field id="email" label="Email">{#snippet children(c)}<input {...c} name="email" type="email" autocomplete="email" required class="field-input" defaultValue={form?.values?.email ?? ''} />{/snippet}</Field>
		<Field id="password" label="Password">{#snippet children(c)}<PasswordInput {...c} name="password" autocomplete="current-password" required />{/snippet}</Field>
		<p class="text-right text-sm"><a class="link" href="/forgot-password">Forgot your password?</a></p>
		<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Signing in…' : 'Sign in'}</Button>
	</form>
	<div class="mt-5 border-t pt-4 lg:mt-8 lg:pt-6">
		<p class="text-muted-foreground mb-2 text-center lg:mb-3 text-sm">New to UBuild?</p>
		<Button href="/register" variant="outline" size="lg" class="w-full">Create an account</Button>
	</div>
</AuthCard>
