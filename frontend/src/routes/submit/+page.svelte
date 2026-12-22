<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit, type FormResult } from '#lib/form.ts';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
</script>

<svelte:head><title>Submit a project | UBuild</title></svelte:head>
<AuthCard title="Submit a project" text="Start with a name. We save a private draft that you can finish at your own pace, then send for review.">
	<form method="POST" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b) })}>
		<Field id="title" label="Project title" error={form?.fields?.title}>{#snippet children(c)}<input {...c} name="title" required maxlength="100" class="field-input" defaultValue={form?.values?.title ?? ''} />{/snippet}</Field>
		<Button type="submit" size="lg" class="w-full" disabled={busy}>Start draft</Button>
	</form>
</AuthCard>
