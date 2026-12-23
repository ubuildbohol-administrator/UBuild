<script lang="ts">
	import Download from '@lucide/svelte/icons/download';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import PrintableId from '#lib/components/PrintableId.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';

	let { data } = $props();
	const [title, text] = $derived(
		data.card.request === 'ready'
			? ['Your printed card is ready', 'Get it from the UBuild team and pay ₱100 when you receive it.']
			: data.card.request
				? ['Your printed card is on its way', 'We will notify you when it is ready. You pay ₱100 when you receive it.']
				: ['Want it as a real card?', 'We print your ID on a PVC card, front and back. A printed card costs ₱100, which you pay when you receive it.']
	);
</script>

<svelte:head><title>My ID | UBuild</title></svelte:head>
<h1>My ID</h1>
<p class="text-muted-foreground mt-1 max-w-prose">Press the card to turn it over. Anyone who scans the QR code on the back opens your public profile and projects. Your ID number contains your student ID, so only show the card to people you trust with it.</p>
<div class="mt-8 grid items-start gap-8 xl:grid-cols-[minmax(0,30rem)_minmax(0,1fr)]">
	<div>
		<PrintableId person={data.me.person} card={data.card} qr={data.qr} print={data.me.role === 'administrator'}>
			<Button variant="outline" href={data.qr} download="ubuild-qr-{data.me.person.handle}.svg"><Download aria-hidden="true" />Save QR</Button>
			<Button variant="outline" href="/u/{data.me.person.handle}">See profile</Button>
		</PrintableId>
	</div>
	<section class="panel mx-auto w-full max-w-120 space-y-4 p-5 sm:p-6 xl:max-w-none" aria-labelledby="printed">
		<div><h2 id="printed" class="text-lg">{title}</h2><p class="text-muted-foreground mt-1">{text}</p></div>
		{#if data.card.request === 'requested'}
			<ConfirmForm action="?/cancel" trigger="Cancel request" title="Cancel your card?" text="Nothing is printed or charged. You can ask again later." confirm="Cancel the card" success="Your request is cancelled." danger />
		{:else if !data.card.request}
			{#if data.me.verification_status === 'verified'}
				<ConfirmForm action="?/request" trigger="Request a PVC card" variant="default" title="Request a printed card?" text="It costs ₱100, paid when you receive it. We print your name, photo, badge and student ID as they are on your card, so check them first." confirm="Request for ₱100" success="Requested. We will notify you when it is ready." />
			{:else}<p class="text-muted-foreground text-sm">You can request one once your university affiliation is confirmed.</p>{/if}
		{/if}
	</section>
</div>
