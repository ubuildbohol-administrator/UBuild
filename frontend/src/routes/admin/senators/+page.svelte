<script lang="ts">
	import { enhance } from '$app/forms';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import Countdown from '#lib/components/Countdown.svelte';
	import CreatorCard from '#lib/components/CreatorCard.svelte';
	import Field from '#lib/components/Field.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { request } from '#lib/client.ts';
	import { submit } from '#lib/form.ts';
	import type { Person } from '#lib/types.ts';

	let { data } = $props();
	const SEATS = 10;
	const senators = $derived(data.senate.senators);
	let q = $state('');
	let people = $state.raw<Person[]>();
	const found = $derived(people?.filter((p) => !senators.some((s) => s.id === p.id)));
	let timer: ReturnType<typeof setTimeout>;
	function search() {
		clearTimeout(timer);
		const text = q.trim();
		if (text.length < 2) return void (people = undefined);
		timer = setTimeout(async () => {
			const result = await request<Person[]>('GET', `/users?q=${encodeURIComponent(text)}`).catch(() => null);
			if (result && text === q.trim()) people = result.data;
		}, 250);
	}
	$effect(() => () => clearTimeout(timer));
</script>

<svelte:head><title>Senators | UBuild administration</title></svelte:head>
<div class="space-y-6">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<h1>Senators</h1>
			<p class="text-muted-foreground mt-1 max-w-xl">Up to {SEATS} people choose the project on the <a class="link" href="/spotlight">Spotlight billboard</a>, one vote each per week. A seat gives no access to Administration, and senators are named on the Spotlight page.</p>
		</div>
		<Countdown until={data.senate.closes_at} label="Vote closes in" />
	</div>
	<section class="panel p-5 sm:p-6" aria-labelledby="seats">
		<div class="flex flex-wrap items-baseline justify-between gap-x-4"><h2 id="seats">Seats</h2><p class="num text-muted-foreground text-sm">{senators.length} of {SEATS} taken, {data.senate.voted} voted this week</p></div>
		{#if senators.length}
			<ul class="mt-6 space-y-9">
				{#each senators as person (person.id)}
					<li class="flex items-center gap-3">
						<div class="min-w-0 flex-1"><CreatorCard {person} /></div>
						<ConfirmForm action="/admin/senators" trigger="Remove" title="Remove {person.name} from the senate?" text="Their vote of this week is removed too. You can appoint them again later." confirm="Remove" success="{person.name} is no longer a senator." danger><input type="hidden" name="person" value={person.id} /></ConfirmForm>
					</li>
				{/each}
			</ul>
		{:else}<p class="text-muted-foreground mt-2">Nobody holds a seat yet. Appoint your first senator below.</p>{/if}
	</section>
	{#if senators.length < SEATS}
		<section class="panel space-y-4 p-5 sm:p-6" aria-label="Appoint a senator">
			<Field id="appoint" label="Appoint a senator" hint="Search by name. Only verified members can hold a seat, and they get a notification.">{#snippet children(c)}<input {...c} type="search" bind:value={q} oninput={search} autocomplete="off" maxlength="60" class="field-input" />{/snippet}</Field>
			{#if found}
				<ul class="space-y-9 pt-4" aria-label="People found">
					{#each found as person (person.id)}
						<li class="flex items-center gap-3">
							<div class="min-w-0 flex-1"><CreatorCard {person} /></div>
							<form method="POST" use:enhance={submit({ success: `${person.name} is now a senator.` })}><input type="hidden" name="person" value={person.id} /><input type="hidden" name="seated" value="yes" /><Button type="submit" variant="outline" size="sm">Appoint<span class="sr-only"> {person.name}</span></Button></form>
						</li>
					{:else}<li class="text-muted-foreground text-sm">No other verified member with that name.</li>{/each}
				</ul>
			{/if}
		</section>
	{/if}
</div>
