<script lang="ts">
	import { enhance } from '$app/forms';
	import { refreshAll } from '$app/navigation';
	import Avatar from '#lib/components/Avatar.svelte';
	import Field from '#lib/components/Field.svelte';
	import PictureEditor from '#lib/components/PictureEditor.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';

	let { data, form: raw } = $props();
	const form = $derived(raw as FormResult);
	const values = $derived({ ...data.profile, ...form?.values });
	const errors = $derived(form?.fields ?? {});
	let busy = $state(false);
	const LINKS = [
		['github_url', 'GitHub', 'https://github.com/…'],
		['linkedin_url', 'LinkedIn', 'https://www.linkedin.com/in/…'],
		['portfolio_url', 'Portfolio', 'https://…']
	] as const;
</script>

<svelte:head><title>Public profile | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-6">
	<div><h1>Public profile</h1><p class="text-muted-foreground mt-1">Shown at <a class="link" href="/u/{data.me.person.handle}">your profile page</a>.</p></div>
	<PictureEditor path="/me/avatar" what="picture" present={!!data.me.person.avatar} onchange={() => refreshAll()}><Avatar person={data.me.person} class="size-20 text-xl" /></PictureEditor>
	<form method="POST" class="space-y-5" use:enhance={submit({ busy: (b) => (busy = b), success: 'Profile saved.' })}>
		<Field id="handle" label="Username" hint="3 to 30 letters, numbers and hyphens. If you change it, links to your old profile address stop working." error={errors.handle}>{#snippet children(c)}
			<div class="relative"><span class="text-muted-foreground pointer-events-none absolute inset-y-0 left-3 flex items-center" aria-hidden="true">@</span><input {...c} name="handle" required maxlength="30" autocomplete="username" autocapitalize="none" spellcheck="false" class="field-input pl-8!" defaultValue={values.handle} /></div>
		{/snippet}</Field>
		<Field id="bio" label="About you" optional error={errors.bio}>{#snippet children(c)}<textarea {...c} name="bio" rows="4" maxlength="600" class="field-input" defaultValue={values.bio}></textarea>{/snippet}</Field>
		{#each LINKS as [name, label, placeholder] (name)}
			<Field id={name} {label} optional error={errors[name]}>{#snippet children(c)}<input {...c} {name} type="url" {placeholder} class="field-input" defaultValue={values[name] ?? ''} />{/snippet}</Field>
		{/each}
		<fieldset class="space-y-3">
			<legend class="mb-2 text-sm font-semibold">Privacy</legend>
			<label class="flex items-start gap-2.5"><input type="checkbox" name="is_public" defaultChecked={values.is_public} class="accent-primary mt-1 size-4" /><span>Public profile<span class="text-muted-foreground block text-sm">When off, visitors see only your name, department and picture, and people search leaves you out. Your published projects stay listed on their own pages.</span></span></label>
			<label class="flex items-start gap-2.5"><input type="checkbox" name="show_achievements" defaultChecked={values.show_achievements} class="accent-primary mt-1 size-4" /><span>Show weekly top-three results<span class="text-muted-foreground block text-sm">Places your projects took on the leaderboard.</span></span></label>
		</fieldset>
		<Button type="submit" disabled={busy}>Save profile</Button>
	</form>
</div>
