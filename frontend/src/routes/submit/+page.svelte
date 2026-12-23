<script lang="ts">
	import { enhance } from '$app/forms';
	import { submit, type FormResult } from '#lib/form.ts';
	import Avatar from '#lib/components/Avatar.svelte';
	import Verified from '#lib/components/Verified.svelte';
	import AuthCard from '#lib/components/AuthCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	let busy = $state(false);
</script>

<svelte:head><title>Submit a project | UBuild</title></svelte:head>
<AuthCard title="Submit a project" text="Start with a name. We save a private draft that you can finish at your own pace, then send for review.">
	{#if data.me}
		<div class="bg-muted mb-5 flex items-center gap-3 rounded-lg p-3">
			<Avatar person={data.me.person} class="size-11 text-sm" />
			<p class="min-w-0 flex-1"><span class="text-muted-foreground block text-sm">Publishing as</span><span class="flex items-center gap-1 font-semibold"><span class="truncate">{data.me.person.name}</span>{#if data.me.person.verified}<Verified pioneer={data.me.person.pioneer} ceo={data.me.person.ceo} />{/if}</span></p>
		</div>
	{/if}
	<form method="POST" class="space-y-4" use:enhance={submit({ busy: (b) => (busy = b) })}>
		<Field id="title" label="Project title" error={form?.fields?.title}>{#snippet children(c)}<input {...c} name="title" required maxlength="100" class="field-input" defaultValue={form?.values?.title ?? ''} />{/snippet}</Field>
		<Button type="submit" size="lg" class="w-full" disabled={busy}>{busy ? 'Starting your draft…' : 'Start draft'}</Button>
	</form>
</AuthCard>
