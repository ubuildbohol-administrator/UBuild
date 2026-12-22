<script lang="ts">
	import { enhance } from '$app/forms';
	import { replaceState } from '$app/navigation';
	import { page } from '$app/state';
	import { onMount, untrack } from 'svelte';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import CodeField from '#lib/components/CodeField.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
	let again: HTMLFormElement;
	/** Seconds until another code may be sent. Zero without scripts, so the button works there. */
	let left = $state(0);
	let step = $state(untrack(() => (data.full ? 'full' : data.wait ? 'soon' : 'sent')));
	const action = (name: string) => `?/${name}&next=${encodeURIComponent(page.url.searchParams.get('next') ?? '')}`;
	const text = $derived(
		step === 'full'
			? `UBuild has sent all the emails it can for now. If you have an unused code for ${data.email} from the last hour, it still works. Otherwise, try again later.`
			: step === 'soon'
				? `We sent a code to ${data.email} moments ago. If you already used it, a new one is on its way in ${left || data.wait} seconds.`
				: `We sent a code to ${data.email}. Enter it to finish signing in.`
	);

	onMount(() => {
		left = data.wait || (data.full ? 0 : 60);
		const timer = setInterval(() => {
			if (left > 0 && --left === 0 && step === 'soon') again.requestSubmit();
		}, 1000);
		return () => clearInterval(timer);
	});
	function sent() {
		step = 'sent';
		left = 60;
		// Loading the page again must not count down and send once more.
		const url = new URL(location.href);
		url.searchParams.delete('wait');
		replaceState(url, {});
	}
</script>

<svelte:head><title>Enter your code | UBuild</title><meta name="robots" content="noindex" /></svelte:head>
<AuthCard title="Check your email" {text}>
	<form method="POST" action={action('enter')} class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b), quiet: true })}>
		<CodeField error={form?.fields?.code} />
		<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Checking the code…' : 'Sign in'}</Button>
	</form>
	<div class="mt-5 flex flex-wrap items-center justify-between gap-2 text-sm">
		<form bind:this={again} method="POST" action={action('again')} use:enhance={submit({ success: 'We sent you a new code.', done: sent })}>
			{#if left}<span class="text-muted-foreground num">New code in {left}s</span>{:else}<button class="link">Send another code</button>{/if}
		</form>
		<a class="link" href="/sign-in">Use another account</a>
	</div>
</AuthCard>
