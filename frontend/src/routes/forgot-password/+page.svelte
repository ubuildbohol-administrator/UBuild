<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit } from '#lib/form.ts';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { form } = $props();
	let busy = $state(false);
</script>

<svelte:head><title>Reset your password | UBuild</title></svelte:head>
{#if form?.success}
	<AuthCard title="Check your email" text="If an account uses that address, a link to choose a new password is on its way. It works for one hour."><Button href="/sign-in" variant="outline">Back to sign in</Button></AuthCard>
{:else}
	<AuthCard title="Reset your password" text="We will email you a link to choose a new one." message={form?.message}>
		<form method="POST" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), quiet: true })}>
			<Field id="email" label="Email">{#snippet children(c)}<input {...c} name="email" type="email" autocomplete="email" required class="field-input" />{/snippet}</Field>
			<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Sending…' : 'Send link'}</Button>
		</form>
	</AuthCard>
{/if}
