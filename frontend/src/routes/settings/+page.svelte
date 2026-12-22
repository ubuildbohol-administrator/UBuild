<script lang="ts">
	import Pencil from '@lucide/svelte/icons/pencil';
	import { enhance } from '$app/forms';
	import { goto, refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import Avatar from '#lib/components/Avatar.svelte';
	import Field from '#lib/components/Field.svelte';
	import PictureEditor from '#lib/components/PictureEditor.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { submit, type FormResult } from '#lib/form.ts';
	import { SOCIALS, shortLink } from '#lib/socials.ts';

	let { data, form: raw } = $props();
	const LOCKED = '/settings';
	// Kept in the address, so the Edit and Link buttons also work before scripts load.
	const editing = $derived(page.url.searchParams.get('edit'));
	const form = $derived(raw as FormResult);
	const values = $derived({ ...data.profile, ...form?.values });
	const errors = $derived(form?.fields ?? {});
	let busy = $state(false);
	const close = () => goto(LOCKED, { reset: false });
	const focus = (el: HTMLInputElement) => el.focus();
</script>

<svelte:head><title>Public profile | UBuild</title></svelte:head>
<div class="max-w-2xl space-y-6" data-sveltekit-reset="off">
	<div><h1>Public profile</h1><p class="text-muted-foreground mt-1">Shown at <a class="link" href="/u/{data.me.person.handle}" data-sveltekit-reset="">your profile page</a>.</p></div>

	<section class="panel space-y-6 p-5 sm:p-6" aria-label="Picture and username">
		<PictureEditor path="/me/avatar" what="picture" present={!!data.me.person.avatar} onchange={() => refreshAll()}><Avatar person={data.me.person} class="size-20 text-xl" /></PictureEditor>
		<!-- "edit" stays in the address, so a refused entry keeps its box open. -->
		<form method="POST" action="?/username&edit=username" use:enhance={submit({ success: 'Username changed.', done: close })}>
			{#key editing === 'username'}
				<Field id="handle" label="Username" hint={editing === 'username' ? '3 to 30 letters, numbers and hyphens. Links to your old profile address stop working.' : undefined} error={editing === 'username' ? errors.handle : undefined}>{#snippet children(c)}
					<div class="flex flex-wrap gap-2">
						<fieldset disabled={editing !== 'username'} class="relative min-w-48 flex-1">
							<span class="text-muted-foreground pointer-events-none absolute inset-y-0 left-3 flex items-center" aria-hidden="true">@</span>
							<input {...c} name="handle" required maxlength="30" autocomplete="off" autocapitalize="none" spellcheck="false" class="field-input pl-8!" defaultValue={values.handle} {@attach (el: HTMLInputElement) => { if (editing === 'username') focus(el); }} />
						</fieldset>
						{#if editing === 'username'}<Button type="submit" class="h-11">Save</Button><Button href={LOCKED} variant="ghost" class="h-11">Cancel</Button>
						{:else}<Button href="?edit=username" variant="outline" class="h-11"><Pencil aria-hidden="true" />Edit<span class="sr-only">username</span></Button>{/if}
					</div>
				{/snippet}</Field>
			{/key}
		</form>
	</section>

	<section class="panel p-5 sm:p-6" aria-labelledby="socials">
		<h2 id="socials" class="text-lg">Social accounts</h2>
		<p class="text-muted-foreground mt-1 text-sm">Shown as buttons on your public profile. Link only the ones you want people to see.</p>
		<ul class="mt-3 divide-y">
			{#each SOCIALS as { key, name, icon } (key)}
				{const url = $derived(data.profile[key])}
				<li class="py-3 last:pb-0">
					<div class="flex min-h-10 items-center gap-3">
						<span class="flex size-10 shrink-0 items-center justify-center rounded-full {url ? 'bg-primary text-primary-foreground' : 'bg-muted text-muted-foreground'}"><svg viewBox="0 0 24 24" class="size-4.5 fill-current" aria-hidden="true"><path fill-rule="evenodd" d={icon} /></svg></span>
						<div class="min-w-0 flex-1">
							<h3 class="text-base leading-tight">{name}</h3>
							{#if url}<a class="text-muted-foreground line-clamp-2 text-sm break-all hover:underline" href={url} target="_blank" rel="noopener">{shortLink(url)}</a>{:else}<p class="text-muted-foreground text-sm">Not linked</p>{/if}
						</div>
						{#if editing !== key}
							<Button class={url ? 'max-sm:px-2' : ''} href="?edit={key}" variant={url ? 'ghost' : 'outline'} size="sm">{url ? 'Change' : 'Link'}<span class="sr-only">{' '}{name}</span></Button>
							{#if url}
								<form method="POST" action="?/social" use:enhance={submit({ success: `${name} was removed.` })}><input type="hidden" name="site" value={key} /><Button class="max-sm:px-2" type="submit" variant="ghost" size="sm">Remove<span class="sr-only">{' '}{name}</span></Button></form>
							{/if}
						{/if}
					</div>
					{#if editing === key}
						<form method="POST" action="?/social&edit={key}" class="mt-3 sm:pl-13" use:enhance={submit({ success: `${name} is linked.`, done: close })}>
							<input type="hidden" name="site" value={key} />
							<Field id={key} label="Your {name} username or link" error={errors[key]}>{#snippet children(c)}
								<div class="flex flex-wrap gap-2">
									<input {...c} name="link" required maxlength="300" autocomplete="off" autocapitalize="none" spellcheck="false" class="field-input min-w-48 flex-1" defaultValue={values[key] ?? ''} {@attach focus} />
									<Button type="submit" class="h-11">Save</Button><Button href={LOCKED} variant="ghost" class="h-11">Cancel</Button>
								</div>
							{/snippet}</Field>
						</form>
					{/if}
				</li>
			{/each}
		</ul>
	</section>

	<form method="POST" action="?/profile" class="space-y-6" use:enhance={submit({ busy: (b) => (busy = b), success: 'Profile saved.' })}>
		<section class="panel space-y-5 p-5 sm:p-6" aria-label="About and portfolio">
			<Field id="bio" label="About you" optional error={errors.bio}>{#snippet children(c)}<textarea {...c} name="bio" rows="4" maxlength="600" class="field-input" defaultValue={values.bio}></textarea>{/snippet}</Field>
			<Field id="portfolio_url" label="Online portfolio" optional hint="Your own website, or a page that shows your work." error={errors.portfolio_url}>{#snippet children(c)}<input {...c} name="portfolio_url" type="url" placeholder="https://" class="field-input" defaultValue={values.portfolio_url ?? ''} />{/snippet}</Field>
		</section>
		<fieldset class="panel space-y-3 p-5 sm:p-6" aria-labelledby="privacy">
			<h2 id="privacy" class="text-lg">Privacy</h2>
			<label class="flex items-start gap-2.5"><input type="checkbox" name="is_public" defaultChecked={values.is_public} class="accent-primary mt-1 size-4" /><span>Public profile<span class="text-muted-foreground block text-sm">When off, visitors see only your name, department and picture, and people search leaves you out. Your published projects stay listed on their own pages.</span></span></label>
			<label class="flex items-start gap-2.5"><input type="checkbox" name="show_achievements" defaultChecked={values.show_achievements} class="accent-primary mt-1 size-4" /><span>Show weekly top-three results<span class="text-muted-foreground block text-sm">Places your projects took on the leaderboard.</span></span></label>
		</fieldset>
		<Button type="submit" disabled={busy}>Save profile</Button>
	</form>
</div>
