<script lang="ts">
	import Download from '@lucide/svelte/icons/download';
	import ConfirmForm from '#lib/components/ConfirmForm.svelte';
	import MemberId from '#lib/components/MemberId.svelte';
	import PrintableId from '#lib/components/PrintableId.svelte';
	import { Button } from '#lib/components/ui/button/index.ts';
	import { memberNo } from '#lib/format.ts';

	let { data } = $props();
	const Card = $derived(data.me.role === 'administrator' ? PrintableId : MemberId);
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
<p class="text-muted-foreground mt-1 max-w-prose">Press the card to turn it over. Anyone who scans the QR code on the back opens your public profile and projects.</p>
<div class="mt-8 space-y-8">
	<div><Card person={data.me.person} card={data.card} qr={data.qr} /></div>
	<div class="flex flex-wrap justify-center gap-2">
		<Button variant="outline" href={data.qr} download="{memberNo(data.card)}-qr.svg"><Download aria-hidden="true" />Save the QR code</Button>
		<Button variant="outline" href="/u/{data.me.person.handle}">See your profile</Button>
	</div>
	<section class="panel mx-auto flex max-w-2xl flex-wrap items-center justify-between gap-4 p-5 sm:p-6" aria-labelledby="printed">
		<div class="min-w-0 flex-1 basis-72"><h2 id="printed" class="text-lg">{title}</h2><p class="text-muted-foreground mt-1">{text}</p></div>
		{#if data.card.request === 'requested'}
			<ConfirmForm action="?/cancel" trigger="Cancel request" title="Cancel your card?" text="Nothing is printed or charged. You can ask again later." confirm="Cancel the card" success="Your request is cancelled." danger />
		{:else if !data.card.request}
			{#if data.me.verification_status === 'verified'}
				<ConfirmForm action="?/request" trigger="Request a PVC card" variant="default" title="Request a printed card?" text="It costs ₱100, paid when you receive it. We print your name, photo and badge as they are on your ID, so check them first." confirm="Request for ₱100" success="Requested. We will notify you when it is ready." />
			{:else}<p class="text-muted-foreground text-sm">You can request one once your university affiliation is confirmed.</p>{/if}
		{/if}
	</section>
</div>
