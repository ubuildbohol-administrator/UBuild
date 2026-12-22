<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit, type FormResult } from '#lib/form.ts';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import NewPasswordFields from '#lib/components/NewPasswordFields.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { form } = $props();
	let busy = $state(false);
</script>

<svelte:head><title>Choose a new password | UBuild</title></svelte:head>
<AuthCard title="Choose a new password" text="You will be signed out on your other devices.">
	<form method="POST" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), quiet: true, success: 'Your password was changed.' })}>
		<NewPasswordFields errors={(form as FormResult)?.fields ?? {}} />
		<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Saving…' : 'Save password'}</Button>
	</form>
</AuthCard>
