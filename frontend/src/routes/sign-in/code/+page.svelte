<script lang="ts">
	import { enhance } from '$app/forms';
	import { page } from '$app/state';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import CodeField from '#lib/components/CodeField.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
	const action = (name: string) => `?/${name}&next=${encodeURIComponent(page.url.searchParams.get('next') ?? '')}`;
</script>

<svelte:head><title>Enter your code | UBuild</title><meta name="robots" content="noindex" /></svelte:head>
<AuthCard title="Check your email" text="We sent a code to {data.email}. Enter it to finish signing in.">
	<form method="POST" action={action('enter')} class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), quiet: true })}>
		<CodeField error={form?.fields?.code} />
		<Button type="submit" size="lg" class="w-full" disabled={busy}>Sign in</Button>
	</form>
	<div class="mt-5 flex flex-wrap items-center justify-between gap-2 text-sm">
		<form method="POST" action={action('again')} use:enhance={submit({ success: 'We sent you a new code.' })}><button class="link">Send another code</button></form>
		<a class="link" href="/sign-in">Use another account</a>
	</div>
</AuthCard>
